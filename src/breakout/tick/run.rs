//! Фаза 2, портфель: `run_tick` (`RunOpts`) — занятость монет, места, заявки входа и лесенки, итог `TickResult`.

use super::entry::{
    e1_decision, ek_decision, entry_at, entry_decision, first_take, lot2_decision, lot2_dist,
    lot2x_decision, old_entry, with_slip, xb_decision, zone_top, EntryDec, EntryRej, Lot2Dec,
    LotFill,
};
use super::maker::{lot2_decision_mk, mk_decision};
use super::plan::{exit_units, level_ctx, LevelCtx, TickOut};
use super::settle::{settle_tick, TickTrade};
use super::sigs::TSig;
use super::sim::{entry_stop_px, sim_fill_mem, simulate_tick, Cursor};
use super::src::TradeSrc;
use super::ticksize::{tick_at, PxGcd};
use super::DAY_MS;
use crate::breakout::data::{ColSpec, Sym, COUNT_DAYS, MIN_MS};
use crate::breakout::orders::{
    OrdEv, EV_CANCEL, EV_FILL, EV_PLACE, OID_E1, OID_E2, OID_EL, OID_G, TY_COND, TY_LIMIT,
    TY_MARKET,
};
use crate::breakout::params::{ExitCfg, Params, PortCfg, U_XB};
use crate::breakout::trade::{frac, ExitKind, NOTIONAL_U};
use crate::breakout::{funnel, volstop, Side};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// TK-808 (`gk`): ступень `j` (2…K) лесенки первой пачки — лимит (рама), размер (мкУЕ), стоп (рама, = стоп ступени 1), исход заявки и лот.
#[derive(Debug, Clone)]
pub struct LadStep {
    pub j: u8,
    pub limit: i64,
    pub u: i64,
    pub stop: i64,
    pub end: crate::breakout::flot::StepEnd,
    pub out: Option<TickOut>,
}

/// TK-808 (`gk`): журнал заявок ступеней `g2…gK` — постановка в `live` (вход + `lat`), исполнение или снятие с причиной, затем заявки лота ступени
/// (номер лота в журнале — `j + 1`: 0 — e1, 1 — e2).
fn ladder_orders(v: &mut Vec<OrdEv>, side: Side, live: i64, lad: &[LadStep]) {
    let s = side.s();
    for g in lad {
        let oid = OID_G + g.j;
        let lot = g.j + 1;
        let mut p = OrdEv::new(
            live,
            EV_PLACE,
            oid,
            TY_LIMIT,
            s * g.limit,
            g.u,
            "ladder step",
        );
        p.lot = lot;
        v.push(p);
        let mut e = match &g.out {
            Some(o) => OrdEv::new(
                o.entry_ms, EV_FILL, oid, TY_LIMIT, o.entry_px, g.u, g.end.why,
            ),
            None => OrdEv::new(
                g.end.ms,
                EV_CANCEL,
                oid,
                TY_LIMIT,
                s * g.limit,
                g.u,
                g.end.why,
            ),
        };
        e.lot = lot;
        v.push(e);
        if let Some(o) = &g.out {
            v.extend(o.ord.iter().map(|e| OrdEv { lot, ..*e }));
        }
    }
}

#[derive(Debug, Clone)]
pub struct TickResult {
    pub trades: Vec<TickTrade>,
    /// §13.16: отвергнутые входом сигналы (монета, уровень, `sig_ms`, причина).
    pub entry_rej: Vec<(u16, u32, i64, EntryRej)>,
    pub daily: [f64; COUNT_DAYS],
    pub coinday: BTreeMap<(u16, usize), f64>,
    /// Отказы: уровень израсходован, монета занята, пауза монеты, общая пауза, потолок P, нет исхода.
    pub rej: [u64; 6],
    /// §13.19 (`e2`): лот 2 — вошёл сразу (цена лота 1 уже в пределах d), вошёл позже, отменён (лот 1 закрыт / цена пересекла уровень), отказ (за уровнем / нет ленты).
    pub lot2: [u64; 4],
    /// §13.28 (`mk > 0`): заявки лота 1 — заполнено, не заполнено, снято уровнем (число отказов `notick` — в `entry_rej`).
    pub mk: [u64; 3],
    /// TK-660 (`ek > 0`): приказы E(k) — исполнено, снято за 60 мин, снято уровнем, отказ входа после срабатывания (`stale` / `beyond`),
    /// не поставлено (порог за уровнем, `noroom`).
    pub ek: [u64; 5],
    /// TK-669 (`xb > 0`): приказы на пробой — исполнено, снято за 60 мин, отказ входа после срабатывания (нет ленты стороны).
    pub xb: [u64; 3],
    /// TK-681 (`sm`): сделки (по лоту 1) — стоп от уровня или `nx` сдвинут нижним зажимом; прежний зажим `вход − 1e-8` сработал бы.
    pub floor: [u64; 2],
    /// TK-679 (`pr`, `pw`): окон сбора; окон с двумя и более кандидатами; окон, где первым по `pr` стал не первый по прежнему порядку;
    /// входов после окна; отказов входа после окна (уровень достигнут / нет ленты / за уровнем); сигналов, переставленных `pr` внутри одной мс.
    pub prio: [u64; 6],
    /// TK-749 (`P42_FUNNEL`): отказы портфеля по сигналам — (монета, номер уровня, минута сигнала, причина 0…4 как в `rej`); без воронки пусто.
    pub rej_log: Vec<(u16, u32, u32, u8)>,
    /// TK-832 (`sw`): судьба сигналов рождённых уровней перепробоя — отказы портфеля 0…4 как в `rej`, 5 — нет исхода (вход отвергнут), 6 — сделка.
    pub sw_rej: [u64; 7],
}

impl TickResult {
    /// Пустой результат (режим `P42_SIGSX_ONLY`, §13.18: только сигналы и дампы, без портфеля и без сделок).
    pub fn empty() -> TickResult {
        TickResult {
            trades: Vec::new(),
            entry_rej: Vec::new(),
            daily: [0.0; COUNT_DAYS],
            coinday: BTreeMap::new(),
            rej: [0; 6],
            lot2: [0; 4],
            mk: [0; 3],
            ek: [0; 5],
            xb: [0; 3],
            floor: [0; 2],
            prio: [0; 6],
            rej_log: Vec::new(),
            sw_rej: [0; 7],
        }
    }
}

/// TK-679 (`pr`): значение приоритета кандидата по закрытым минутам до минуты сигнала `t` (больше — раньше): 1 — NATR(30) минуты `t−1`,
/// 2 — оборот за 15 минут `t−15 … t−1`, 3 — за 60; 0 — приоритета нет (прежний порядок).
pub fn prio_val(sym: &Sym, t: usize, pr: u8) -> i64 {
    prio_val_u(sym, t, pr, None)
}

/// `prio_val` с источником приоритета `pr = 1` (TK-776 V3 `upr`; `None` — NATR30).
pub fn prio_val_u(sym: &Sym, t: usize, pr: u8, upr: Option<ColSpec>) -> i64 {
    match pr {
        1 => sym
            .col(upr.unwrap_or(ColSpec::Natr(30)))
            .map_or(-1, |v| i64::from(v[t - 1])),
        2 => sym.pq[t] - sym.pq[t - 15],
        3 => sym.pq[t] - sym.pq[t - 60],
        _ => 0,
    }
}

/// TK-679 (`pw`): вход кандидата после окна сбора — решение в `t_dec` (конец окна). Сделка в `(сигнал, t_dec]` на уровне или за ним — кандидат снят
/// (`Touched`); иначе вход по ленте на `t_dec + lat` с прежними проверками (`stale`, `beyond`).
pub fn late_entry(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    t_dec: i64,
) -> EntryDec {
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms > t_dec {
            break;
        }
        if side.s() * px >= sig.lp {
            return EntryDec::Reject(EntryRej::Touched);
        }
    }
    let t = t_dec + ex.lat_ms;
    zone_top(
        src,
        sym,
        side,
        sig,
        ex,
        t,
        entry_at(src, sym, side, (t / DAY_MS) as usize, t, sig.lp, ex),
    )
}

/// TK-773b: решение условного входа для журнала заявок — (цена условия, вердикт, момент события, причина).
type L2Ord = (i64, Lot2Dec, i64, &'static str);

/// TK-743: заявки сделки — входы лотов и выходы лотов из `TickOut::ord`. Вход лота 1 — рыночная заявка (лимитная у мейкера), поставлена в момент сигнала, исполнена в момент входа;
/// второй вход (`e2`) — условная заявка на цене `уровень − d`, поставлена в момент входа лота 1, исполнена / снята по решению `lot2_decision`.
#[allow(clippy::too_many_arguments)]
fn entry_orders(
    sg: &TSig,
    ex: &ExitCfg,
    side: Side,
    tr: &TickOut,
    tr2: Option<&TickOut>,
    lots: (i64, i64),
    plan: (bool, i64),
    l2: Option<(i64, Lot2Dec, i64, &'static str)>,
    e1c: Option<(Option<&TickOut>, i64, L2Ord)>,
) -> Vec<OrdEv> {
    let s = side.s();
    let (maker, plan_px) = plan;
    let typ = if maker { TY_LIMIT } else { TY_MARKET };
    let note = if maker {
        "maker entry"
    } else if ex.tape_entry() {
        "ew proxy price"
    } else {
        "next side trade"
    };
    let mut v = Vec::with_capacity(tr.ord.len() + tr2.map_or(0, |t| t.ord.len()) + 8);
    let px0 = if plan_px != 0 { plan_px } else { tr.entry_px };
    // TK-773b: при сигнале линии лот 1 — лот линии (`el`)
    let (oid1, note) = if sg.lx != 0 && ex.pl == 0 {
        (OID_EL, "line lot: first trade past the line")
    } else if sg.lx != 0 {
        // TK-808 (`pl`): первая пачка — первая сделка за порогом места
        (OID_E1, "first lot: first trade past the pl threshold")
    } else {
        (OID_E1, note)
    };
    v.push(OrdEv::new(sg.ms, EV_PLACE, oid1, typ, px0, lots.0, note));
    v.push(OrdEv::new(
        tr.entry_ms,
        EV_FILL,
        oid1,
        typ,
        tr.entry_px,
        lots.0,
        "",
    ));
    if let Some((trig, dec, ms, why)) = l2 {
        let mut p = OrdEv::new(
            tr.entry_ms,
            EV_PLACE,
            OID_E2,
            TY_COND,
            s * trig,
            lots.1,
            if ex.e2x_bp > 0 {
                "e2x stop beyond level + X"
            } else {
                "e2 at level - d"
            },
        );
        p.lot = 1;
        v.push(p);
        let mut e = match (dec, tr2) {
            (Lot2Dec::Fill { .. }, Some(t2)) => {
                let mut f = OrdEv::new(
                    t2.entry_ms,
                    EV_FILL,
                    OID_E2,
                    TY_COND,
                    t2.entry_px,
                    lots.1,
                    why,
                );
                f.aux = ms;
                f
            }
            _ => OrdEv::new(ms, EV_CANCEL, OID_E2, TY_COND, s * trig, lots.1, why),
        };
        e.lot = 1;
        v.push(e);
    }
    if let Some((t1, u3, (trig, dec, ms, why))) = e1c {
        // TK-773b: e1 — условная заявка на краю зоны входа, лот 2 сделки линии
        let mut p = OrdEv::new(
            tr.entry_ms,
            EV_PLACE,
            OID_E1,
            TY_COND,
            s * trig,
            u3,
            "e1 at zone top",
        );
        p.lot = 2;
        v.push(p);
        let mut e = match (dec, t1) {
            (Lot2Dec::Fill { .. }, Some(t1)) => {
                let mut f = OrdEv::new(t1.entry_ms, EV_FILL, OID_E1, TY_COND, t1.entry_px, u3, why);
                f.aux = ms;
                f
            }
            _ => OrdEv::new(ms, EV_CANCEL, OID_E1, TY_COND, s * trig, u3, why),
        };
        e.lot = 2;
        v.push(e);
    }
    v.extend(tr.ord.iter().copied());
    if let Some(t2) = tr2 {
        v.extend(t2.ord.iter().map(|e| OrdEv { lot: 1, ..*e }));
    }
    if let Some((Some(t1), _, _)) = e1c {
        v.extend(t1.ord.iter().map(|e| OrdEv { lot: 2, ..*e }));
    }
    v
}

struct Open {
    exit_ms: i64,
    sym: usize,
    key: u64,
    kind: ExitKind,
    /// TK-660 (`ek`): не позиция, а живой приказ E(k), снятый без входа: держит монету и место до `exit_ms`, на паузы и серии стопов не влияет.
    hold: bool,
}

/// Путь входа варианта (TK-806, аудит TK-762 D2): ключи `mk` (§13.28, вход лимиткой: 1 — mk1, 2 — mk2), `ek` (TK-660, вход по подтверждению E(k), бп),
/// `xb` (TK-669, вход за уровнем, тысячные NATR); все требуют `ew > 0` и несовместимы друг с другом. `RunOpts::default()` — путь тейкера на сигнале.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunOpts {
    pub mk: u8,
    pub ek: i64,
    pub xb: i64,
}

impl RunOpts {
    /// Путь входа из ключей варианта.
    pub fn of(p: &Params) -> RunOpts {
        RunOpts {
            mk: p.mk,
            ek: p.ek,
            xb: p.xb,
        }
    }
}

/// Состояние портфеля `run_tick` (TK-809, аудит D11): занятые монеты, паузы, серии стопов, сданные уровни, попытки, открытые позиции.
struct Book {
    busy: Vec<bool>,
    cool_until: Vec<i64>,
    cpause_until: Vec<i64>,
    streak: Vec<usize>,
    gstops: VecDeque<i64>,
    gpause_until: i64,
    consumed: HashSet<u64>,
    /// TK-773 (`zn`): попыток по уровню (ключ sym|level)
    attempts: HashMap<u64, u8>,
    open: Vec<Open>,
}

fn min_ms(m: usize) -> i64 {
    m as i64 * MIN_MS
}

impl Book {
    fn new(ns: usize) -> Self {
        Book {
            busy: vec![false; ns],
            cool_until: vec![0i64; ns],
            cpause_until: vec![0i64; ns],
            streak: vec![0usize; ns],
            gstops: VecDeque::new(),
            gpause_until: 0i64,
            consumed: HashSet::new(),
            attempts: HashMap::new(),
            open: Vec::new(),
        }
    }

    /// Позиции с выходом не позже `t` закрываются: монета свободна, остывание, серии стопов монеты и общие (паузы `mm`, `ww`), сдача уровня.
    fn close_due(&mut self, t: i64, pc: &PortCfg) {
        while !self.open.is_empty() && self.open[0].exit_ms <= t {
            let o = self.open.remove(0);
            self.busy[o.sym] = false;
            if o.hold {
                continue;
            }
            self.cool_until[o.sym] = o.exit_ms + min_ms(pc.cool_min);
            if o.kind == ExitKind::HardStop {
                if pc.reentry == 1 {
                    self.consumed.insert(o.key);
                }
                // TK-773 (`zn`): жёсткий стоп оставляет уровень живым, пока попыток ≤ zn
                if pc.zn > 0 && self.attempts.get(&o.key).is_some_and(|&a| a <= pc.zn) {
                    self.consumed.remove(&o.key);
                }
                self.streak[o.sym] += 1;
                if self.streak[o.sym] >= pc.m_stops {
                    self.cpause_until[o.sym] = o.exit_ms + min_ms(pc.mm_min);
                    self.streak[o.sym] = 0;
                }
                self.gstops.push_back(o.exit_ms);
                while let Some(&f) = self.gstops.front() {
                    if o.exit_ms >= f + min_ms(pc.w_min) {
                        self.gstops.pop_front();
                    } else {
                        break;
                    }
                }
                if self.gstops.len() >= pc.s_glob {
                    if pc.ww_min > 0 {
                        self.gpause_until = o.exit_ms + min_ms(pc.ww_min);
                    }
                    self.gstops.clear();
                }
            } else {
                self.streak[o.sym] = 0;
            }
        }
    }

    /// Отказ портфеля сигналу (номер счётчика `TickResult::rej`): 0 — уровень сдан, 1 — монета занята (`busy`), 2 — остывание / пауза монеты,
    /// 3 — общая пауза, 4 — нет мест.
    fn reject(&self, si: usize, key: u64, t: i64, pc: &PortCfg) -> Option<usize> {
        if self.consumed.contains(&key) {
            return Some(0);
        }
        // §13.21 (`busy = 0`): монета с открытой позицией принимает сигналы других уровней
        if pc.busy && self.busy[si] {
            return Some(1);
        }
        if t < self.cool_until[si] || t < self.cpause_until[si] {
            return Some(2);
        }
        if t < self.gpause_until {
            return Some(3);
        }
        if self.open.len() >= pc.p {
            return Some(4);
        }
        None
    }
}

/// Портфель стороны по сигналам-сделкам (как `portfolio::run`; паузы — в мс); путь входа — `o`.
pub fn run_tick(
    syms: &[Sym],
    sigs: &[TSig],
    side: Side,
    ex: &ExitCfg,
    pc: &PortCfg,
    src: &dyn TradeSrc,
    o: RunOpts,
) -> TickResult {
    let RunOpts { mk, ek, xb } = o;
    let ns = syms.len();
    let mut res = TickResult {
        trades: Vec::new(),
        entry_rej: Vec::new(),
        daily: [0.0; COUNT_DAYS],
        coinday: BTreeMap::new(),
        rej: [0; 6],
        lot2: [0; 4],
        mk: [0; 3],
        ek: [0; 5],
        xb: [0; 3],
        floor: [0; 2],
        prio: [0; 6],
        rej_log: Vec::new(),
        sw_rej: [0; 7],
    };
    // TK-688 (`e1t`): вход одной лимитной заявкой — мейкер (комиссия, проскальзывание 0, счётчики заявок), как у `mk`
    let maker = mk > 0 || ex.e1t != 0;
    let entry_slip = if maker { 0 } else { ex.slip_bps };
    let mut tick_cache: HashMap<(u16, usize), PxGcd> = HashMap::new();
    let mut book = Book::new(ns);
    // TK-679 (`pr`): сигналы с одним и тем же временем — по приоритету, затем прежний порядок
    let by_prio;
    let sigs: &[TSig] = if pc.pr > 0 {
        let mut v = sigs.to_vec();
        v.sort_unstable_by_key(|s| {
            let pv = prio_val_u(&syms[s.sym as usize], s.t as usize, pc.pr, pc.upr);
            (s.ms, std::cmp::Reverse(pv), s.dist, s.sym, s.level)
        });
        res.prio[5] = v
            .iter()
            .zip(sigs)
            .filter(|(a, b)| (a.sym, a.level) != (b.sym, b.level))
            .count() as u64;
        by_prio = v;
        &by_prio
    } else {
        sigs
    };
    // TK-679 (`pw`): окно сбора — номера сигналов, конец открытого окна, момент решения разбираемого окна
    let mut batch: Vec<u32> = Vec::new();
    let mut batch_end: Option<i64> = None;
    let mut flush: Option<i64> = None;
    let (mut next, mut bi) = (0usize, 0usize);
    loop {
        let (sg, t, late) = if let Some(tf) = flush {
            if bi == batch.len() {
                flush = None;
                batch.clear();
                continue;
            }
            bi += 1;
            (&sigs[batch[bi - 1] as usize], tf, true)
        } else if let Some(e) = batch_end.filter(|&e| next == sigs.len() || sigs[next].ms > e) {
            let old = |k: &u32| {
                let s = &sigs[*k as usize];
                (s.dist, s.sym, s.level)
            };
            let first_old = batch.iter().min_by_key(|&k| old(k)).copied();
            batch.sort_unstable_by_key(|k| {
                let s = &sigs[*k as usize];
                let pv = prio_val_u(&syms[s.sym as usize], s.t as usize, pc.pr, pc.upr);
                (std::cmp::Reverse(pv), old(k))
            });
            res.prio[1] += u64::from(batch.len() > 1);
            res.prio[2] += u64::from(first_old != batch.first().copied());
            batch_end = None;
            flush = Some(e);
            bi = 0;
            continue;
        } else if next < sigs.len() {
            next += 1;
            (&sigs[next - 1], sigs[next - 1].ms, false)
        } else {
            break;
        };
        book.close_due(t, pc);
        let si = sg.sym as usize;
        // TK-832 (`swc`, PS-1135): рождённый уровень — свой ключ счёта сделок (старший бит номера уровня), сделка по заколотому уровню его не занимает
        let key =
            (u64::from(sg.sym) << 32) | u64::from(sg.level) | if sg.sw.own { 1 << 31 } else { 0 };
        if let Some(k) = book.reject(si, key, t, pc) {
            res.rej[k] += 1;
            if sg.sw.case != 0 {
                res.sw_rej[k] += 1;
            }
            if funnel::on() {
                res.rej_log.push((sg.sym, sg.level, sg.t, k as u8));
            }
            continue;
        }
        if pc.pw_ms > 0 && !late {
            // идёт окно — кандидат в него; последнее свободное место — кандидат открывает окно
            if batch_end.is_some() {
                batch.push((next - 1) as u32);
                continue;
            }
            if book.open.len() + 1 >= pc.p {
                batch_end = Some(t + pc.pw_ms);
                batch.push((next - 1) as u32);
                res.prio[0] += 1;
                continue;
            }
        }
        let sym = &syms[si];
        // TK-776 V3: единицы механик выхода (`u*`); `natr` — единица выхода (столбец `natr_e8` сделки)
        let units = exit_units(sym, ex, sg.t as usize);
        let natr = units.base;
        let mut dec = EntryDec::Next;
        let mut tr2: Option<TickOut> = None;
        let lc = level_ctx(sym, side, sg, ex);
        // TK-832 (`swb`, PS-1136): цена стопа рождённого уровня (рама) — `swb = 1`: `min(H, N) − шаг` (фаза 1, `SwTag::stop`), `swb = 2`: стоп R2 `s` от `E`; на все лоты позиции
        let sw_stop = match sg.sw.brk {
            1 => Some(sg.sw.stop),
            2 => Some(sg.sw.e - frac(sg.sw.e.abs(), ex.s_pm, 100_000)),
            _ => None,
        };
        // TK-813 (`ps`): стоп по отмене идеи — только у первой пачки; лоты 2, 3 и ступени лесенки — прежний стоп
        let lc2 = LevelCtx { ps: 0, ..lc };
        let split = ex.split();
        // TK-773b (`jw`): сигнал линии — три пачки: линия `jw` %, остаток — e1 и e2 по `w2`; сигнал зоны — прежние два лота
        let line = sg.lx != 0 && ex.pl == 0;
        let (lot_n, lot2_n, lot3_n) = if line {
            let l = NOTIONAL_U * ex.jw_pct / 100;
            let b = (NOTIONAL_U - l) * ex.w2_pct / 100;
            (l, b, NOTIONAL_U - l - b)
        } else {
            // TK-813 (`jq`): у сигнала линии первой пачки (`pl = 1`) второй лот — `jq` % вместо `w2`
            let (a, b) = ex.lots_sig(NOTIONAL_U, sg.lx != 0);
            (a, b, 0)
        };
        // TK-808 (`gk`): лесенка первой пачки — ступень 1 входит долей `w₁/Σw` денег первой пачки, ступени 2…K — лимитками (`flot`)
        let g_sizes = if ex.gk > 0 {
            crate::breakout::flot::sizes(lot_n, ex.gk, ex.gp)
        } else {
            Vec::new()
        };
        let lot_n = g_sizes.first().copied().unwrap_or(lot_n);
        let mut lad: Vec<LadStep> = Vec::new();
        let mut tr3: Option<TickOut> = None;
        let mut l3_ord: Option<(i64, Lot2Dec, i64, &'static str)> = None;
        let mut ek_end: Option<i64> = None;
        let mut xb_end: Option<i64> = None;
        // TK-743: решение о втором входе для журнала заявок — (цена условия, вердикт, момент события, причина)
        let mut l2_ord: Option<(i64, Lot2Dec, i64, &'static str)> = None;
        let mut plan_px = 0i64;
        let tr = if units.ok(ex, xb > 0) {
            dec = if ex.e1t != 0 {
                let mut tick_of = |t: i64| tick_at(src, &sym.name, sg.sym, t, &mut tick_cache);
                e1_decision(src, sym, side, sg, ex, ex.e1t, &mut tick_of)
            } else if maker {
                let mut tick_of = |t: i64| tick_at(src, &sym.name, sg.sym, t, &mut tick_cache);
                mk_decision(src, sym, side, sg, ex, mk, &mut tick_of)
            } else if ek > 0 {
                let (d, end) = ek_decision(src, sym, side, sg, ex, ek);
                ek_end = end;
                d
            } else if xb > 0 {
                let (d, end) = xb_decision(src, sym, side, sg, ex, units.v[U_XB], xb);
                xb_end = end;
                d
            } else if late {
                let d = late_entry(src, sym, side, sg, ex, t);
                res.prio[if matches!(d, EntryDec::Fill { .. }) {
                    3
                } else {
                    4
                }] += 1;
                d
            } else {
                entry_decision(src, sym, side, sg, ex)
            };
            match dec {
                EntryDec::Next => simulate_tick(src, sym, side, sg, units, ex),
                EntryDec::Fill { ms, p0 } => {
                    plan_px = side.s() * p0;
                    let mut t1 = sim_fill_mem(
                        src, &sym.name, ms, p0, side, units, ex, lc, lot_n, entry_slip, sw_stop,
                    );
                    if maker {
                        res.mk[0] += 1;
                    }
                    if ek_end.is_some() {
                        res.ek[0] += 1;
                    }
                    if xb_end.is_some() {
                        res.xb[0] += 1;
                    }
                    if split {
                        // TK-677 (`e2t`): расстояние второго входа — N тиков; тик — по сделкам строго до входа лота 1 (нет тика — отказ лота 2)
                        let d2 = if ex.e2t > 0 {
                            tick_at(src, &sym.name, sg.sym, ms, &mut tick_cache)
                                .map(|tk| ex.e2t * tk)
                        } else {
                            Some(lot2_dist(sg.lp, ex.e2_pm))
                        };
                        let l2 = match d2 {
                            None => Lot2Dec::Reject,
                            Some(d2) if maker => {
                                let mut tick_of =
                                    |t: i64| tick_at(src, &sym.name, sg.sym, t, &mut tick_cache);
                                lot2_decision_mk(
                                    src,
                                    sym,
                                    side,
                                    sg,
                                    ex,
                                    (ms, p0),
                                    t1.exit_ms,
                                    mk,
                                    &mut tick_of,
                                    d2,
                                )
                            }
                            Some(_) if ex.e2x_bp > 0 => {
                                // TK-815 (`e2x`): второй лот — стоп-заявка на `L + X` за уровнем (X — bps цены уровня; 1 bp = 10 тысячных процента)
                                let dx = lot2_dist(sg.lp, ex.e2x_bp * 10);
                                let (l, m, why) = lot2x_decision(
                                    src,
                                    sym,
                                    side,
                                    sg,
                                    ex,
                                    (ms, p0),
                                    t1.exit_ms,
                                    dx,
                                );
                                l2_ord = Some((sg.lp + dx, l, m, why));
                                l
                            }
                            Some(d2) => {
                                let (l, m, why) =
                                    lot2_decision(src, sym, side, sg, ex, (ms, p0), t1.exit_ms, d2);
                                l2_ord = Some((sg.lp - d2, l, m, why));
                                l
                            }
                        };
                        // TK-677 (`s2`): общий стоп позиции — лот 2 наследует цену жёсткого стопа лота 1
                        let stop2 = sw_stop.or_else(|| {
                            ex.s2
                                .then(|| entry_stop_px(p0, side, units, ex, Some(lc), entry_slip))
                        });
                        // TK-800 (`rd`, D1): заполнения лотов (вход, цена, размер, стоп) — для пересчёта с тейком другого лота
                        let mut fills: [Option<LotFill>; 3] =
                            [Some((ms, p0, lot_n, sw_stop)), None, None];
                        match l2 {
                            Lot2Dec::Fill {
                                ms: m2,
                                p0: q0,
                                immediate,
                            } => {
                                res.lot2[usize::from(!immediate)] += 1;
                                fills[1] = Some((m2, q0, lot2_n, stop2));
                                tr2 = Some(sim_fill_mem(
                                    src, &sym.name, m2, q0, side, units, ex, lc2, lot2_n,
                                    entry_slip, stop2,
                                ));
                            }
                            Lot2Dec::Cancel => res.lot2[2] += 1,
                            Lot2Dec::Reject => res.lot2[3] += 1,
                        }
                        if line {
                            // TK-773b: e1 — условный вход на краю зоны (`e` сигнала), снимается, как e2
                            let d1 = lot2_dist(sg.lp, ex.je_pm);
                            let (l3, m3, why3) =
                                lot2_decision(src, sym, side, sg, ex, (ms, p0), t1.exit_ms, d1);
                            l3_ord = Some((sg.lp - d1, l3, m3, why3));
                            if let Lot2Dec::Fill { ms: m3, p0: q3, .. } = l3 {
                                fills[2] = Some((m3, q3, lot3_n, stop2));
                                tr3 = Some(sim_fill_mem(
                                    src, &sym.name, m3, q3, side, units, ex, lc2, lot3_n,
                                    entry_slip, stop2,
                                ));
                            }
                        }
                        if ex.gk > 0 {
                            // TK-808 (`gk`): ступени 2…K — лимитки с `вход + lat`, стоп — цена стопа ступени 1
                            let stop1 = entry_stop_px(p0, side, units, ex, Some(lc), entry_slip);
                            let tick = tick_at(src, &sym.name, sg.sym, ms, &mut tick_cache);
                            let lims = crate::breakout::flot::limits(p0, ex, tick);
                            let mut until = (t1.exit_ms, "step 1 closed");
                            for ft in [first_take(Some(&t1)), first_take(tr2.as_ref())]
                                .into_iter()
                                .flatten()
                            {
                                if ft < until.0 {
                                    until = (ft, "first take of the position");
                                }
                            }
                            let day = (ms.max(0) / DAY_MS) as usize;
                            let base = day as i64 * DAY_MS;
                            let idx = src.day(&sym.name, day).map_or(0, |v| {
                                v.partition_point(|x| base + i64::from(x.off()) <= ms)
                            });
                            let mut cur = Cursor::new(src, &sym.name, day, idx);
                            let mut outs: Vec<Option<TickOut>> = vec![None; lims.len()];
                            let ends = crate::breakout::flot::scan(
                                &mut || cur.next_tick(),
                                side.s(),
                                sg.lp,
                                ms + ex.lat_ms,
                                &lims,
                                until,
                                &mut |k, fm| {
                                    let o = sim_fill_mem(
                                        src,
                                        &sym.name,
                                        fm,
                                        lims[k],
                                        side,
                                        units,
                                        ex,
                                        lc2,
                                        g_sizes[k + 1],
                                        0,
                                        Some(stop1),
                                    );
                                    let ft = first_take(Some(&o));
                                    outs[k] = Some(o);
                                    ft
                                },
                            );
                            for (k, (end, out)) in ends.into_iter().zip(outs).enumerate() {
                                lad.push(LadStep {
                                    j: (k + 2) as u8,
                                    limit: lims[k],
                                    u: g_sizes[k + 1],
                                    stop: stop1,
                                    end,
                                    out,
                                });
                            }
                        }
                        // TK-800 (`rd`, D1): возврат к уровню после тейка любого лота позиции — лот пересчитывается со временем первого тейка других лотов, пока
                        // времена не перестанут меняться. Решения о лотах 2, 3 (по выходу лота 1) не пересчитываются: ход лота меняется только после тейка другого
                        // лота, а тот исполняется после своего заполнения.
                        if ex.rt_d1 && ex.rt_k {
                            // TK-808: ступени лесенки 2…K — лоты 3… (мейкер, без проскальзывания входа)
                            let nl = 3 + lad.len();
                            let mut ext: Vec<Option<i64>> = vec![None; nl];
                            for _ in 0..4 {
                                let mut ft = vec![
                                    first_take(Some(&t1)),
                                    first_take(tr2.as_ref()),
                                    first_take(tr3.as_ref()),
                                ];
                                ft.extend(lad.iter().map(|g| first_take(g.out.as_ref())));
                                let mut changed = false;
                                for i in 0..nl {
                                    let (fl, slip) = match i {
                                        0..=2 => (fills[i], entry_slip),
                                        _ => {
                                            let g = &lad[i - 3];
                                            let f = g
                                                .out
                                                .as_ref()
                                                .map(|o| (o.entry_ms, g.limit, g.u, Some(g.stop)));
                                            (f, 0)
                                        }
                                    };
                                    let Some((m, q, n, sp)) = fl else {
                                        continue;
                                    };
                                    let x = (0..nl).filter(|&j| j != i).filter_map(|j| ft[j]).min();
                                    if x == ext[i] {
                                        continue;
                                    }
                                    ext[i] = x;
                                    changed = true;
                                    let lci = LevelCtx {
                                        tk_ext: x,
                                        ..if i == 0 { lc } else { lc2 }
                                    };
                                    let o = sim_fill_mem(
                                        src, &sym.name, m, q, side, units, ex, lci, n, slip, sp,
                                    );
                                    match i {
                                        0 => t1 = o,
                                        1 => tr2 = Some(o),
                                        2 => tr3 = Some(o),
                                        _ => lad[i - 3].out = Some(o),
                                    }
                                }
                                if !changed {
                                    break;
                                }
                            }
                        }
                        if maker && ex.keep_orders {
                            // заявки мейкера (`mk`, `e1t`) в журнале — без подробностей: условие и причина не восстанавливаются
                            l2_ord = Some((
                                sg.lp - d2.unwrap_or(0),
                                l2,
                                t1.exit_ms,
                                "maker lot 2: untraced",
                            ));
                        }
                    }
                    Some(t1)
                }
                EntryDec::Reject(why) => {
                    if maker {
                        match why {
                            EntryRej::Unfilled => res.mk[1] += 1,
                            EntryRej::Touched => res.mk[2] += 1,
                            _ => {}
                        }
                    }
                    if why == EntryRej::NoRoom {
                        res.ek[4] += 1;
                    }
                    if xb_end.is_some() {
                        res.xb[usize::from(why != EntryRej::Unfilled) + 1] += 1;
                    }
                    if let Some(end) = ek_end.or(xb_end) {
                        // TK-660 / TK-669: живой приказ E(k) / на пробой занимал монету и место в портфеле до снятия
                        if ek_end.is_some() {
                            res.ek[match why {
                                EntryRej::Unfilled => 1,
                                EntryRej::Touched => 2,
                                _ => 3,
                            }] += 1;
                        }
                        book.busy[si] = true;
                        book.open.push(Open {
                            exit_ms: end,
                            sym: si,
                            key,
                            kind: ExitKind::Forced,
                            hold: true,
                        });
                        book.open.sort_by_key(|o| o.exit_ms);
                    }
                    res.entry_rej.push((sg.sym, sg.level, sg.ms, why));
                    None
                }
            }
        } else {
            None
        };
        let Some(tr) = tr else {
            res.rej[5] += 1;
            if sg.sw.case != 0 {
                res.sw_rej[5] += 1;
            }
            continue;
        };
        res.floor[0] += u64::from(tr.floor[0]);
        res.floor[1] += u64::from(tr.floor[1]);
        if pc.reentry == 0 {
            book.consumed.insert(key);
        }
        let att = if pc.zn > 0 {
            let a = book.attempts.entry(key).or_insert(0);
            *a += 1;
            *a
        } else {
            1
        };
        book.busy[si] = true;
        // §13.19: позиция из двух лотов — выход последнего лота; «стоп», если хоть один лот закрыт стопом
        let (exit_all, kind_all) = match &tr2 {
            Some(t2) => (
                tr.exit_ms.max(t2.exit_ms),
                if tr.kind == ExitKind::HardStop || t2.kind == ExitKind::HardStop {
                    ExitKind::HardStop
                } else if t2.exit_ms > tr.exit_ms {
                    t2.kind
                } else {
                    tr.kind
                },
            ),
            None => (tr.exit_ms, tr.kind),
        };
        // TK-773b: третий лот (e1 сделки линии) — то же правило
        let (exit_all, kind_all) = match &tr3 {
            Some(t3) => (
                exit_all.max(t3.exit_ms),
                if kind_all == ExitKind::HardStop || t3.kind == ExitKind::HardStop {
                    ExitKind::HardStop
                } else if t3.exit_ms > exit_all {
                    t3.kind
                } else {
                    kind_all
                },
            ),
            None => (exit_all, kind_all),
        };
        // TK-808 (`gk`): исполненные ступени лесенки — то же правило
        let (exit_all, kind_all) =
            lad.iter()
                .filter_map(|g| g.out.as_ref())
                .fold((exit_all, kind_all), |(e, k), t| {
                    (
                        e.max(t.exit_ms),
                        if k == ExitKind::HardStop || t.kind == ExitKind::HardStop {
                            ExitKind::HardStop
                        } else if t.exit_ms > e {
                            t.kind
                        } else {
                            k
                        },
                    )
                });
        book.open.push(Open {
            exit_ms: exit_all,
            sym: si,
            key,
            kind: kind_all,
            hold: false,
        });
        book.open.sort_by_key(|o| o.exit_ms);
        let mut st = settle_tick(sym, side, &tr, lot_n, !maker);
        // TK-808 (`gk`): ступени лесенки — деньги первой пачки (мейкер на входе)
        for g in &lad {
            if let Some(o) = &g.out {
                let sg2 = settle_tick(sym, side, o, g.u, false);
                st.gross += sg2.gross;
                st.fees += sg2.fees;
                st.funding += sg2.funding;
                st.daily.extend(sg2.daily);
            }
        }
        let net1 = split.then_some(st.gross - st.fees + st.funding);
        if let Some(t2) = &tr2 {
            let s2 = settle_tick(sym, side, t2, lot2_n, !maker);
            st.gross += s2.gross;
            st.fees += s2.fees;
            st.funding += s2.funding;
            st.daily.extend(s2.daily);
        }
        if let Some(t3) = &tr3 {
            let s3 = settle_tick(sym, side, t3, lot3_n, !maker);
            st.gross += s3.gross;
            st.fees += s3.fees;
            st.funding += s3.funding;
            st.daily.extend(s3.daily);
        }
        for (d, v) in &st.daily {
            res.daily[*d] += v;
            *res.coinday.entry((sg.sym, *d)).or_insert(0.0) += v;
        }
        let ord = if ex.keep_orders {
            let mut o = entry_orders(
                sg,
                ex,
                side,
                &tr,
                tr2.as_ref(),
                (lot_n, lot2_n),
                (maker, plan_px),
                l2_ord,
                l3_ord.map(|o| (tr3.as_ref(), lot3_n, o)),
            );
            ladder_orders(&mut o, side, tr.entry_ms + ex.lat_ms, &lad);
            o
        } else {
            Vec::new()
        };
        if sg.sw.case != 0 {
            res.sw_rej[6] += 1;
        }
        res.trades.push(TickTrade {
            sym: sg.sym,
            level: sg.level,
            sig_ms: sg.ms,
            sig_min: sg.t,
            entry_ms: tr.entry_ms,
            exit_ms: exit_all,
            entry_px: tr.entry_px,
            kind: kind_all,
            takes: tr.takes
                + tr2.as_ref().map_or(0, |t| t.takes)
                + tr3.as_ref().map_or(0, |t| t.takes)
                + lad
                    .iter()
                    .filter_map(|g| g.out.as_ref())
                    .map(|t| t.takes)
                    .sum::<u32>(),
            gross: st.gross,
            fees: st.fees,
            funding: st.funding,
            net: st.gross - st.fees + st.funding,
            legs: tr.legs.clone(),
            natr_e8: natr,
            dist: sg.dist,
            ws: sg.ws,
            old_entry: if matches!(dec, EntryDec::Fill { .. }) {
                old_entry(src, sym, side, sg, ex)
                    .map(|(ms, px)| (ms, with_slip(side, px, ex.slip_bps)))
            } else {
                None
            },
            kind1: tr.kind,
            tl: tr.tl,
            lot2: tr2,
            vd_pm: volstop::stop_pm(ex, lc.vol, lc.volz).unwrap_or(-1),
            net1,
            ord,
            line_px: side.s() * sg.lx,
            lot3: tr3,
            att,
            lad,
        });
    }
    res
}
