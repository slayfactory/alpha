//! Фаза 1, по минуткам: уровень → кандидаты (уровень, минута); шаги отсева и воронка (`candidates_group`, `cands_pass`).

use super::ctr::Diag;
use super::entry::lot2_dist;
use super::fresh::{
    approach_pm, fq_drift_back, fq_in_band, fq_run_back, fresh_ok, fw_parts, fw_reject,
};
use super::mul_div;
use super::plan::gate_unit;
use super::sweep::{sweep_scan, SwOut, SwTag, SW_A};
use crate::breakout::data::{Sym, N_MIN, SCALE, START_MIN};
use crate::breakout::funnel::FunLocal;
use crate::breakout::jline::{JLine, JPar};
use crate::breakout::levels::{pierce_tol, Level};
use crate::breakout::params::SigCfg;
use crate::breakout::place::PChain;
use crate::breakout::weak::{vol_leg, CPar, Casc};
use crate::breakout::{funnel, place, Side};

/// Кандидат: уровень `level` жив в минуте `t`, цена уровня `lp` в длинной раме, минутка по диапазону может дать сигнал.
#[derive(Debug, Clone, Copy)]
pub struct Cand {
    pub t: u32,
    pub level: u32,
    pub lp: i64,
    /// §13.19: дальний край зоны версии цены (длинная рама); без журнала членов — равен `lp`.
    pub far: i64,
    /// TK-773b (`jw`): кандидат линии — порог срабатывания в раме (`линия + допуск`); 0 — кандидат зоны.
    /// TK-808 (`pl` 1, 2): порог первой пачки (рама, `lp − d1`).
    pub lx: i64,
    /// TK-808 (`pl = 3`): начало цепи проторговки + 1 (POC считает фаза 2 по сделкам `[начало, t)`); 0 — нет.
    pub pc: u32,
    /// TK-813 (`ps`): опора стопа первой пачки (рама) — линия на минуте срабатывания (`pl = 1`, сигнал линии), верх цепи проторговки (`pl = 2, 3`); 0 — нет.
    pub pa: i64,
    /// TK-832 (`sw`): метка перепробоя после закола — кандидат рождённого уровня (цена `lp` — экстремум закола `E` или ближний уровень); `case = 0` — обычный уровень.
    pub sw: SwTag,
}

/// Кандидаты (§13.2 п. 1): состояние уровня (запрет, ложный пробой) — по закрытиям минут ≤ `t−1`; пул — по
/// закрытым минутам ≤ `t−1`; минутка по диапазону может дать сделку в зоне входа под уровнем. Затем состояние
/// обновляется минуткой `t` (как в `signals::scan`).
pub fn candidates(sym: &Sym, levels: &[Level], cfg: &SigCfg, side: Side, out: &mut Vec<Cand>) {
    let mut outs = [std::mem::take(out)];
    candidates_group(
        sym,
        levels,
        &[cfg],
        side,
        &mut outs,
        &mut [[0; 4]],
        CandOpts::default(),
    );
    let [o] = outs;
    *out = o;
}

/// TK-683: ключ состояния уровня в `candidates_group` — `SigCfg` без полей, от которых зависит только выдача кандидата
/// (живость, обороты, зона входа, «свежий уровень», цвет, `ap`). Задания с равным ключом и стороной делят один проход по минутам.
pub fn level_state_key(cfg: &SigCfg) -> SigCfg {
    SigCfg {
        natr_min_pm: 0,
        t1h_u: 0,
        t24_u: 0,
        track_pm: 0,
        e_pm: 0,
        color: false,
        ap: 0,
        fr_h_min: 0,
        fr_k: 0,
        fr_share: 0,
        fr_b_pm: 0,
        fw_min: 0,
        fc: 0,
        fx_min: 0,
        nf: 0,
        ev: 0,
        ea_m: 0,
        el_pm: 0,
        eh_pm: 0,
        vx_pm: 0,
        hr_min: 0,
        hw_min: 0,
        nq: 0,
        nr_m: 0,
        nb: 1440,
        // TK-761: `ra`/`raw` — условие выдачи задания; `fq`/`fqb` — цепь проторговки ведётся в проходе (остаются в ключе)
        ra_pm: 0,
        ra_w: 0,
        // TK-814: форма пробоя линии — условие выдачи задания (линия ведётся на задание)
        jv_pct: 0,
        jn_min: 0,
        // TK-811: слабый пробой — условие выдачи задания (каскад ведётся на задание)
        kc: 0,
        kl_pm: 0,
        kh_pm: 0,
        kk: 0,
        kt_pm: 0,
        kw_min: 0,
        ov_m: 0,
        ow_min: 0,
        ob_min: 0,
        om_pm: 0,
        wm: 0,
        evc: None,
        uvx: None,
        ..cfg.clone()
    }
}

/// TK-814 (владелец 01.12 «отрабатывать ее там где она есть в хорошем виде»): форма пробоя линии на минуте `t`, только минуты `< t`.
/// `jv`: оборот 15 мин `[t − 15, t)` ≥ `jv` % среднего поминутного за 1 425 мин `[t − 1440, t − 15)` × 15 (пустые минуты — в среднем);
/// `jn`: возраст линии `t − P1` ≥ `jn` мин. 0 — выкл.
pub fn line_form_ok(
    sym: &Sym,
    cfg: &SigCfg,
    ln: Option<crate::breakout::jline::Ln>,
    t: usize,
) -> bool {
    if cfg.jn_min > 0 && ln.is_none_or(|l| t < l.x1 + cfg.jn_min) {
        return false;
    }
    if cfg.jv_pct > 0 {
        if t < 1440 {
            return false;
        }
        let v15 = i128::from(sym.pq[t] - sym.pq[t - 15]);
        let base = i128::from(sym.pq[t - 15] - sym.pq[t - 1440]);
        if v15 * 1425 * 100 < i128::from(cfg.jv_pct) * 15 * base {
            return false;
        }
    }
    true
}

/// Условие выдачи кандидата одного задания группы (`candidates_group`).
struct Emit<'a> {
    cfg: &'a SigCfg,
    /// Номер задания в группе.
    k: usize,
    /// TK-681 (`nf`): ряд фильтра живости — NATR `natr_p` или источник волатильности.
    live: &'a [i32],
    /// TK-681 (`ev`): ряд зоны входа.
    evol: Option<&'a [i32]>,
    natr_min: i64,
    /// TK-738 (`vx`): ряд RV60 (`vol_for(8)`) и потолок ×1e8; `None` — потолка нет.
    vx: Option<(&'a [i32], i64)>,
    /// TK-738 (`hr`, `hw`): начало и ширина окна часа UTC, минуты суток; `None` — окна нет (`hw = 0` или на все сутки).
    hour: Option<(usize, usize)>,
    /// Зона входа ×1e8: постоянная, при `ev ≠ 0` — её верхняя граница (зажим `eh`, `track`); `None` — границы нет.
    dmax0: Option<i64>,
    /// Нижняя граница зоны входа при `dmax0` для текущей версии цены уровня.
    zone_lo0: i64,
}

/// TK-756 (`nq`, `nb`): сжатие NATR `r ×1000` сигнальной минуты `t` (−1 — значения нет): `nq = 1` — база `nb` минут, кончающаяся за 30 минут до `t`; `nq = 2` — ATR30 на постановке `t_set` версии цены
/// (`Level::fresh_at`: подтверждение последнего присоединившегося пивота, не минута экстремума); окна не пересекаются (`t − t_set ≥ 30`). Значение зависит только от минут `< t`.
pub fn squeeze_of(sym: &Sym, nq: u8, nb: usize, t_set: usize, t: usize) -> i64 {
    match nq {
        1 => sym.squeeze(t, t.wrapping_sub(30), nb),
        2 => sym.squeeze(t, t_set, 30),
        _ => -1,
    }
}

impl Emit<'_> {
    /// Правило «монеты»: `NATR ≥ natr_min` (как раньше) и, при `nq > 0`, сжатие `0 ≤ r ≤ nr`; без значения `r` правило не сдано.
    #[inline]
    fn coin_ok(&self, sym: &Sym, nv: i64, (lv, seg): (&Level, usize), t: usize) -> bool {
        nv >= 0
            && nv >= self.natr_min
            && (self.cfg.nq == 0 || {
                let r = squeeze_of(sym, self.cfg.nq, self.cfg.nb, lv.fresh_at(seg), t);
                r >= 0 && r <= self.cfg.nr_m
            })
    }
}

/// TK-811 (`wm = 1`): минута-кандидат `t` не слабый пробой — заколото ступеней каскада меньше `kc` (`casc` — состояние задания к минуте `t`) и есть нога с объёмом (`ov`);
/// иначе отсев в `Diag::weak_reject`. При `wm = 2` и выключенных ключах — `true` (метка `wm = 2` — на выходе, `weak::weak_at`).
fn weak_ok(
    sym: &Sym,
    e: &Emit,
    casc: Option<&Casc>,
    (s, lp, t): (i64, i64, usize),
    diag: &mut Diag,
) -> bool {
    if e.cfg.wm != 1 {
        return true;
    }
    if let Some(c) = casc.filter(|_| e.cfg.kc > 0) {
        if c.count(e.cfg, lp, t) >= u32::from(e.cfg.kc) {
            diag.weak_reject[0] += 1;
            return false;
        }
    }
    if e.cfg.ov_m > 0 && vol_leg(sym, e.cfg, s, t).0 {
        diag.weak_reject[1] += 1;
        return false;
    }
    true
}

/// TK-749: этап минуты кандидата и независимая маска несданных правил — `(этап, маска)`; `(сторона, минута, цена уровня в раме, значение фильтра живости NATR)`, `touched` — было касание.
/// Этапы (`funnel::STAGE_*`): 1 зона, 2 фильтр монеты (NATR), 3 потолок волатильности и окно часа, 4 оборот за час, 5 оборот за сутки, 6 ожидание после постановки, 7 касание, 8 проторговка = кандидат.
/// Биты маски (`funnel::G_*`): монета, потолок/час, оборот час, оборот сутки, ожидание, касание, доля проторговки, закрытие на уровне. Маска 0 — минута даёт кандидата. Правило свежести без `fw` — бит доли.
fn gate_stage(
    sym: &Sym,
    e: &Emit,
    lv: &Level,
    seg: usize,
    (s, t, lp, nv): (i64, usize, i64, i64),
    touched: bool,
) -> (u8, u8) {
    let mut mk = 0u8;
    if !e.coin_ok(sym, nv, (lv, seg), t) {
        mk |= 1 << funnel::G_NATR;
    }
    let vx_ok = e.vx.is_none_or(|(v, cap)| {
        let x = i64::from(v[t - 1]);
        x >= 0 && x <= cap
    });
    let hr_ok = e
        .hour
        .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw);
    if !(vx_ok && hr_ok) {
        mk |= 1 << funnel::G_VXHR;
    }
    if sym.pq[t] - sym.pq[t - 60] < e.cfg.t1h_u {
        mk |= 1 << funnel::G_T1H;
    }
    if !(e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u) {
        mk |= 1 << funnel::G_T24;
    }
    if lv.src == 0 {
        if e.cfg.fw_min > 0 {
            let p = fw_parts(
                sym,
                e.cfg,
                (lv.fresh_at(seg), lv.ext_at(seg)),
                s,
                lp,
                touched,
                t,
            );
            for (k, g) in [
                funnel::G_WAIT,
                funnel::G_TOUCH,
                funnel::G_SHARE,
                funnel::G_CLOSE,
            ]
            .into_iter()
            .enumerate()
            {
                if !p[k] {
                    mk |= 1 << g;
                }
            }
        } else if !fresh_ok(sym, e.cfg, lv, s, lp, t) {
            mk |= 1 << funnel::G_SHARE;
        }
    }
    // этап — число подряд сданных правил в порядке проверки движка
    let mut st = funnel::STAGE_ZONE;
    for g in [
        funnel::G_NATR,
        funnel::G_VXHR,
        funnel::G_T1H,
        funnel::G_T24,
        funnel::G_WAIT,
        funnel::G_TOUCH,
    ] {
        if mk >> g & 1 == 1 {
            return (st, mk);
        }
        st += 1;
    }
    if mk >> funnel::G_SHARE & 1 == 1 || mk >> funnel::G_CLOSE & 1 == 1 {
        return (st, mk);
    }
    (funnel::STAGE_CAND, mk)
}

/// TK-749: было ли касание по правилу `ft` (0 — касания не требуется, 2 — любое после постановки, иначе — в последних `fk` минутах); те же условия, что у вызова `fresh_fw_ok`.
fn touched_at(cfg: &SigCfg, last_touch: Option<usize>, t: usize) -> bool {
    match cfg.ft {
        0 => true,
        2 => last_touch.is_some(),
        _ => last_touch.is_some_and(|m| m + cfg.fr_k >= t),
    }
}

/// TK-749: значения правил на минуте среза (первая минута периода в зоне входа) — `ключ:значение;…`, целые: `natr` ×1e8, `t1h` / `t24` ×1e5 $, `set` — минут с постановки, `tch` — минут с последнего касания (−1 нет),
/// `in` / `nd` / `by` — минут окна проторговки у уровня / с данными / закрытий на уровне или за ним, `zlo` — нижняя граница зоны входа в реальной цене ×1e8 (0 — границы нет).
fn zone_vals(
    sym: &Sym,
    e: &Emit,
    (lv, seg): (&Level, usize),
    (s, t, lp, nv): (i64, usize, i64, i64),
    (last_touch, zone_lo): (Option<usize>, i64),
) -> String {
    let lim = mul_div(lp.abs(), e.cfg.fr_b_pm, 100_000) as i64;
    let (mut n_in, mut n_data, mut beyond) = (0u32, 0u32, 0u32);
    for m in t.saturating_sub(e.cfg.fr_k)..t {
        if sym.o[m] == 0 {
            continue;
        }
        n_data += 1;
        let c = s * sym.c[m];
        if c >= lp {
            beyond += 1;
        } else if lp - c <= lim {
            n_in += 1;
        }
    }
    let zlo = if zone_lo == i64::MIN { 0 } else { s * zone_lo };
    // TK-756: значения сжатия NATR ×1000 (−1 — нет) — печатаются всегда, независимо от `nq`: `r24`, `r72` (база 1 / 3 суток), `rl` (`rlife`)
    let set = lv.fresh_at(seg);
    format!(
        "natr:{nv};t1h:{};t24:{};set:{};pv:{};tch:{};in:{n_in};nd:{n_data};by:{beyond};zlo:{zlo};r24:{};r72:{};rl:{}",
        sym.pq[t] - sym.pq[t - 60],
        sym.pq[t] - sym.pq[t - 1440],
        t as i64 - set as i64,
        t as i64 - lv.ext_at(seg) as i64,
        last_touch.map_or(-1, |m| t as i64 - m as i64),
        squeeze_of(sym, 1, 1440, set, t),
        squeeze_of(sym, 1, 4320, set, t),
        squeeze_of(sym, 2, 1440, set, t),
    )
}

/// Сток воронки уровней кандидатов (TK-749, TK-754).
#[derive(Default)]
pub enum FunSink<'a> {
    /// Воронка процесса: `P42_UNIVERSE` (`universe::on`) — записи кандидат-минут; `P42_FUNNEL` (`funnel::on`) при одном задании в группе — счётчики;
    /// при журнале запретов (`trace`) — нет.
    #[default]
    Process,
    /// Без воронки.
    Off,
    /// Свои счётчики (тест TK-749).
    Own(&'a mut FunLocal),
}

/// Выходы прохода кандидатов (TK-806, аудит TK-762 D2): журнал запретов уровней `trace` (TK-743) — `(номер уровня, минута, причина)`, первая причина
/// запрета (`ban`, `pk`, `pb`) каждого перехода уровня в «запрещён»; сток воронки `fun`. На кандидатов и счётчики не влияют. `CandOpts::default()` — без
/// журнала, воронка процесса.
#[derive(Default)]
pub struct CandOpts<'a> {
    pub trace: Option<&'a mut Vec<(u32, u32, &'static str)>>,
    pub fun: FunSink<'a>,
    /// Диагностика прохода (TK-809, аудит E1: бывшие глобальные счётчики) — прибавляется сюда; `None` — не нужна.
    pub diag: Option<&'a mut Diag>,
}

/// Кандидаты для группы заданий `cfgs` с одним состоянием уровня (`level_state_key` и сторона равны): состояние (запрет, ложный пробой,
/// приостановка) ведётся один раз, кандидаты выдаются каждому заданию по его условию — в `outs[k]`, счётчики `fg` — в `fgc[k]`.
/// Результат каждого задания тот же, что у отдельного прохода; счётчики `pk` / `pb` (`Diag`) растут на число заданий группы.
/// Счётчики `fg` (TK-669): `fgc[k]` = `[приостановок от pk, от pb, от ban, снятых]`; при `fg = 0` не меняются.
///
/// `fg > 0` («закол прощаем после отката X NATR»): убийцы уровня `ban`, `pk`, `pb` приостанавливают уровень (минута `ts`, действует со следующей),
/// а не убивают его. Приостановка снимается на первой минуте `t > ts`, чей low (в раме стороны) ≤ `lp − lp·NATR[t−1]·X` (NATR нет — не снимается):
/// со следующей минуты уровень снова даёт кандидатов, память касания (`pend`) и метка `pk` сброшены. Минута, снявшая приостановку, сама проверяется
/// убийцами заново (широкая минута с откатом и новым проколом — новая приостановка). Повторное срабатывание убийцы на приостановленном уровне
/// ни время приостановки, ни счётчик не меняет.
pub fn candidates_group(
    sym: &Sym,
    levels: &[Level],
    cfgs: &[&SigCfg],
    side: Side,
    outs: &mut [Vec<Cand>],
    fgc: &mut [[u64; 4]],
    o: CandOpts<'_>,
) {
    let CandOpts { trace, fun, diag } = o;
    let mut own = Diag::default();
    let diag = diag.unwrap_or(&mut own);
    match fun {
        FunSink::Off => cands_pass(sym, levels, cfgs, side, outs, fgc, trace, None, diag),
        FunSink::Own(f) => cands_pass(sym, levels, cfgs, side, outs, fgc, trace, Some(f), diag),
        FunSink::Process => {
            // TK-749: воронка уровней — только при `P42_FUNNEL` и одном задании в группе; счётчики монеты кладутся в общие одним взносом
            let mut fl = if crate::breakout::universe::on() && trace.is_none() {
                // TK-754 (`P42_UNIVERSE`): записи кандидат-минут вселенной, задания групп — ступени зоны
                Some(crate::breakout::universe::local())
            } else if cfgs.len() == 1 && trace.is_none() {
                funnel::local()
            } else {
                None
            };
            cands_pass(sym, levels, cfgs, side, outs, fgc, trace, fl.as_mut(), diag);
            if let Some(l) = &fl {
                if l.uni.is_some() {
                    crate::breakout::universe::flush(&sym.name, l);
                } else {
                    funnel::flush(l);
                }
            }
        }
    }
}

/// Задания прохода (TK-809, аудит D11): ряд живости (`nf`), источник зоны (`ev`), потолок RV60 (`vx`), окно часа (`hw`) и потолок зоны;
/// задание без ряда источника (`nf`, `ev`, `vx`) выпадает. `natr` — единица живости группы.
fn emits<'a>(sym: &'a Sym, cfgs: &[&'a SigCfg], natr: &'a [i32]) -> Vec<Emit<'a>> {
    cfgs.iter()
        .enumerate()
        .filter_map(|(k, &c)| {
            let live = if c.nf == 0 { natr } else { sym.vol_for(c.nf)? };
            let track = c.track_pm * 1000;
            let (evol, dmax0) = if c.ev == 0 {
                (None, Some((c.e_pm * 1000).min(track)))
            } else {
                let ub = (c.eh_pm >= 0 && track >= 0).then(|| (c.eh_pm * 1000).min(track));
                (Some(sym.vol_src(c.ev, c.evc)?), ub)
            };
            // TK-738: потолок RV60 — ряд источника 8 (TK-776 V3: или `uvx`), нет ряда — задания нет (как у `nf`, `ev`)
            let vx = if c.vx_pm != 0 {
                Some((sym.vol_src(8, c.uvx)?, c.vx_pm * 1000))
            } else {
                None
            };
            let hour =
                (c.hw_min > 0 && c.hw_min < 1440).then_some((c.hr_min as usize, c.hw_min as usize));
            Some(Emit {
                cfg: c,
                k,
                live,
                evol,
                natr_min: c.natr_min_pm * 1000,
                vx,
                hour,
                dmax0,
                zone_lo0: i64::MIN,
            })
        })
        .collect()
}

/// Проход `candidates_group` по минутам монеты со стоком воронки `fun`: кандидаты, запреты и счётчики те же при любом `fun`.
#[allow(clippy::needless_range_loop)] // t индексирует сразу несколько рядов монеты
#[allow(clippy::too_many_arguments)]
fn cands_pass(
    sym: &Sym,
    levels: &[Level],
    cfgs: &[&SigCfg],
    side: Side,
    outs: &mut [Vec<Cand>],
    fgc: &mut [[u64; 4]],
    mut trace: Option<&mut Vec<(u32, u32, &'static str)>>,
    mut fun: Option<&mut FunLocal>,
    diag: &mut Diag,
) {
    let s = side.s();
    let Some(&cfg) = cfgs.first() else {
        return;
    };
    // TK-776 V1 (`ug`): единица живости группы — у заданий группы одна (`ug`, `natr_p` входят в `level_state_key`)
    let Some(natr) = gate_unit(sym, cfg) else {
        return;
    };
    // задание без ряда источника (`nf`, `ev`) кандидатов и счётчиков не даёт
    let mut em = emits(sym, cfgs, natr);
    if em.is_empty() {
        return;
    }
    let n_jobs = em.len() as u64;
    if fun.is_some() {
        let e0 = &em[0];
        funnel::set_thr([
            e0.natr_min,
            e0.cfg.t1h_u,
            e0.cfg.t24_u,
            e0.cfg.fw_min as i64,
            e0.cfg.fr_k as i64,
            e0.cfg.fr_share as i64,
            e0.cfg.fr_b_pm,
        ]);
    }
    let mut fg = [0u64; 4];
    let sw = crate::breakout::switches::on();
    let mut swl: Vec<crate::breakout::switches::SwRec> = Vec::new();
    // TK-832 (`sw`): перепробой после закола — рождённые уровни обходятся тем же проходом после исходных; пивоты монеты нужны только случаю (а)
    let swm = cfg.sw;
    let sw_piv = (swm & SW_A != 0 && cfg.lv.lx == 0)
        .then(|| crate::breakout::levels::pivot_minutes(sym, &cfg.lv, side));
    let mut spawned: Vec<(usize, Level, SwTag)> = Vec::new();
    let mut swc = [0u64; 10];
    let zone_lo_of = |lp: i64, dmax: i64| lp - mul_div(lp.abs(), dmax + 1, SCALE) as i64 - 1;
    // TK-773b (`jw`): линия хотя бы у одного задания; допуск пробоя линии — 1 шаг цены ≤ 0,05 %
    let j_on = em.iter().any(|e| e.cfg.jw_pct > 0 || e.cfg.pl == 1);
    // TK-808 (`pl`): место первой пачки хотя бы у одного задания; `pskip` — на минуте у задания годный порог (зона `e` не работает)
    let p_on = em.iter().any(|e| e.cfg.pl > 0);
    let mut pskip = vec![false; if p_on { em.len() } else { 0 }];
    // TK-811 (`kc`, `wm = 1`): каскад хотя бы у одного задания — состояние на задание, переиспользуется по уровням (пересборка на рождении и смене версии)
    let wk_on = em.iter().any(|e| e.cfg.kc > 0 && e.cfg.wm == 1);
    let mut casc: Vec<Casc> = if wk_on {
        vec![Casc::default(); em.len()]
    } else {
        Vec::new()
    };
    let wtick = if wk_on { sym.tick() } else { 0 };
    let jtick = if j_on { sym.tick() } else { 0 };
    let jtol = |lp: i64| pierce_tol(jtick, lp);
    // TK-747 (`pp`): шаг цены монеты для допуска прокола (1 шаг ≤ 0,05 % цены)
    let tick = if cfg.lv.pp { sym.tick() } else { 0 };
    // `bt` (TK-751): шаг биржи на минуте; порог прокола пересчитывается на каждой минуте (шаг меняется редко), без `bt` — порог версии из `marks`
    let bt = cfg.lv.bt;
    // пороги, зависящие только от цены версии уровня, считаются при смене версии, а не на каждой минуте:
    // нижние границы зон входа заданий (возвращается наименьшая), порог возврата `ban`, порог прокола `pk`
    let marks = |lp: i64, em: &mut [Emit]| {
        let mut zone_min = i64::MAX;
        for e in em.iter_mut() {
            e.zone_lo0 = e.dmax0.map_or(i64::MIN, |d| zone_lo_of(lp, d));
            zone_min = zone_min.min(e.zone_lo0);
        }
        (
            zone_min,
            lp - mul_div(lp.abs(), cfg.f_pm, 100_000) as i64,
            lp + if cfg.lv.pp {
                pierce_tol(tick, lp)
            } else {
                mul_div(lp.abs(), cfg.lv.tau_pm, 100_000) as i64
            },
        )
    };
    let n0 = levels.len();
    let mut qi = 0usize;
    while qi < n0 + spawned.len() {
        let lv_own: Level;
        let (li, lv, tag): (usize, &Level, SwTag) = if qi < n0 {
            (qi, &levels[qi], SwTag::default())
        } else {
            let (a, b, c) = &spawned[qi - n0];
            lv_own = b.clone();
            (*a, &lv_own, *c)
        };
        qi += 1;
        // TK-832 (`swf`, PS-1135): рождённый уровень не ждёт свежести — правило `fw` целиком (ожидание, окно `fx`, касание, закрытие), как уровень с источником `lx`
        let fw_free = lv.src != 0 || (cfg.swf != 0 && tag.case != 0);
        let mut sw_pierce: Option<(usize, usize)> = None;
        // TK-832 (`swb`, PS-1136): рождённый уровень — пробой `E` есть вход, а не смерть; на подходе входа нет; `swb_done` — пробой уже был (один кандидат на уровень)
        let swb_lv = cfg.swb != 0 && tag.case != 0;
        let mut swb_done = false;
        let end = (lv.end as usize).min(N_MIN);
        let mut seg = 0;
        let mut price = lv.segs[0].1;
        let mut far = lv.far_edge(0, s);
        let (mut zone_min, mut back, mut pk_thr) = marks(s * price, &mut em);
        let mut pend: Option<usize> = None;
        let mut forbidden = false;
        let mut pk_dead = false;
        // TK-747 (`fw`): после постановки версии цены была минута с high не ниже `lp − τ` (по минутам < t); при смене версии пересчитывается по окну `[постановка, t)`
        let fw_on = em.iter().any(|e| e.cfg.fw_min > 0);
        // TK-747 (В-197, критик б): касание — подход к самой цене уровня: high не ниже `lp − допуск прокола` (1 шаг цены, если он ≤ 0,05 % цены; иначе нужен high ≥ lp)
        let ftick = if fw_on { sym.tick() } else { 0 };
        // `ft` (общий у прохода: входит в ключ состояния уровня): 1 — полоса «шаг цены», касание в `[max(set, t − fk), t)`; 2 — полоса `τ`, касание в любой минуте `[set, t)`; 0 — касания нет (оно — присоединение пивота, уже в `set`)
        let ftk = cfg.ft;
        // `bt`: полоса касания минуты `m` — по шагу биржи на этой минуте
        let touch_band = |lp: i64, m: usize| {
            if ftk == 2 {
                lp - mul_div(lp.abs(), cfg.lv.tau_pm, 100_000) as i64
            } else if bt {
                lp - pierce_tol(sym.tick_at(m, true), lp)
            } else {
                lp - pierce_tol(ftick, lp)
            }
        };
        let touch_hi = |m: usize| {
            if s > 0 {
                sym.h[m]
            } else {
                -sym.l[m]
            }
        };
        // TK-747 (`fw`): минута последнего касания (по минутам < t); допуск требует касания в последних `fk` минутах
        let fk_max = em.iter().map(|e| e.cfg.fr_k).max().unwrap_or(0);
        // касание — подход к уровню ПОСЛЕ постановки версии цены (`set`): экстремум самого нового пивота (до его подтверждения) касанием не считается, окно — `[max(set, t − fk), t)`
        let last_before = |t: usize, lp: i64, set: usize| -> Option<usize> {
            (if ftk == 2 {
                set
            } else {
                t.saturating_sub(fk_max).max(set)
            }..t)
                .rev()
                .find(|&m| sym.o[m] != 0 && touch_hi(m) >= touch_band(lp, m))
        };
        let mut last_touch: Option<usize> = None;
        if fw_on {
            last_touch = last_before(lv.born as usize, s * price, lv.fresh_at(0));
        }
        // TK-761 (`fq`, общий у прохода: входит в ключ состояния уровня): длина цепи проторговки, кончающейся минутой `t − 1` (не больше `fq`); при смене версии — заново по `[постановка, t)`
        // TK-775 (`P42_SW`): цепь и отрыв ведутся всегда (полоса режима, предел `FQ_CAP`), но не отсеивают — значения пишутся на кандидате
        let fq_on = (cfg.fq_min > 0 || sw) && lv.src == 0;
        let fq_cap = if sw {
            crate::breakout::switches::FQ_CAP
        } else {
            cfg.fq_min
        };
        let fq_b = if sw {
            crate::breakout::switches::fqb_pm()
        } else {
            cfg.fq_b_pm
        };
        let fq_lim = |lp: i64| mul_div(lp.abs(), fq_b, 100_000) as i64;
        // отрыв (закрытие дальше `fqb` от уровня после постановки) убивает уровень навсегда (`fq_dead`; отдельно от `forbidden`: снятие приостановки `fg` его не возвращает)
        let (mut fq_run, mut fq_dead) = if fq_on {
            let (lp0, set0, b0) = (s * price, lv.fresh_at(0), lv.born as usize);
            (
                fq_run_back(sym, s, lp0, fq_lim(lp0), set0, b0, fq_cap),
                fq_drift_back(sym, s, lp0, fq_lim(lp0), set0, b0),
            )
        } else {
            (0, false)
        };
        // TK-761: исход уровня для `Diag::fq_diag` — живой в периоде, дал кандидата, цепь ≥ `fq` была (до гибели), отсев `fq` на подходе, первым убил отрыв
        let (mut q_alive, mut q_cand, mut q_cons, mut q_rej) = (false, false, false, false);
        let mut q_drift_first = false;
        // TK-669 (`fg`): минута приостановки уровня
        let mut susp: Option<usize> = None;
        // TK-749 (воронка): лучший этап уровня в периоде, была ли живая минута, убит ли минутным проколом внутри периода
        let (mut f_best, mut f_alive, mut f_pp, mut f_first) = (0u8, false, None::<usize>, 0usize);
        let (mut f_seen, mut f_sh_seen, mut f_sh_best) = ([0u64; 4], [0u64; 4], 0u8);
        // первая минута периода в зоне входа (живой уровень) и маска несданных правил на ней
        let mut f_zone: Option<(usize, u8)> = None;
        let mut f_zv = String::new();
        // TK-773b (`jw`): наклонная линия на минутках — состояние на задание
        let mut jl: Vec<JLine> = if j_on {
            vec![JLine::default(); em.len()]
        } else {
            Vec::new()
        };
        // TK-808 (`pl` 2, 3): цепь проторговки на задание; при смене версии — заново по `[постановка, t)`
        let pch_back = |e: &Emit, lp: i64, set: usize, t: usize| {
            if e.cfg.pl >= 2 {
                PChain::back(sym, s, (lp, place::band_lim(lp, e.cfg.ph_pm), set), t)
            } else {
                PChain::default()
            }
        };
        let mut pch: Vec<PChain> = if p_on {
            em.iter()
                .map(|e| pch_back(e, s * price, lv.fresh_at(0), lv.born as usize))
                .collect()
        } else {
            Vec::new()
        };
        for t in lv.born as usize..end {
            let seg0 = seg;
            while seg + 1 < lv.segs.len() && lv.segs[seg + 1].0 as usize <= t {
                seg += 1;
                price = lv.segs[seg].1;
                far = lv.far_edge(seg, s);
                (zone_min, back, pk_thr) = marks(s * price, &mut em);
            }
            if fw_on && seg != seg0 {
                last_touch = last_before(t, s * price, lv.fresh_at(seg));
            }
            // TK-811: каскад к минуте `t` — шаг минуты `t − 1`; на рождении и смене версии цены — заново
            if wk_on {
                let (lp1, set1) = (s * price, lv.fresh_at(seg));
                for (ei, e) in em.iter().enumerate() {
                    if e.cfg.kc == 0 || e.cfg.wm != 1 {
                        continue;
                    }
                    let cp = CPar::of(e.cfg, lp1, set1, wtick);
                    if t == lv.born as usize || seg != seg0 {
                        casc[ei].rebuild(sym, s, &cp, t);
                    } else {
                        casc[ei].push(sym, s, &cp, t - 1);
                    }
                }
            }
            if fq_on && seg != seg0 {
                let (lp1, set1) = (s * price, lv.fresh_at(seg));
                fq_run = fq_run_back(sym, s, lp1, fq_lim(lp1), set1, t, fq_cap);
                if !fq_dead && fq_drift_back(sym, s, lp1, fq_lim(lp1), set1, t) {
                    fq_dead = true;
                    q_drift_first = !forbidden;
                }
            }
            if p_on && seg != seg0 {
                let (lp1, set1) = (s * price, lv.fresh_at(seg));
                for (ei, e) in em.iter().enumerate() {
                    pch[ei] = pch_back(e, lp1, set1, t);
                }
            }
            if j_on && !swb_lv {
                let lp = s * price;
                let set = lv.fresh_at(seg);
                let hi_of = |m: usize| (sym.o[m] != 0).then(|| touch_hi(m));
                for (ei, e) in em.iter().enumerate() {
                    if e.cfg.jw_pct == 0 && e.cfg.pl != 1 {
                        continue;
                    }
                    let jp = JPar {
                        k: e.cfg.jk,
                        g: e.cfg.jg_min,
                        a: e.cfg.ja_min,
                        x_pm: e.cfg.jx_pm,
                        tol: jtol(lp),
                        n: e.cfg.jt,
                    };
                    // TK-808 (`pl = 1`): линия первой пачки — между краем `e2` и `jd`
                    let band = (
                        if e.cfg.pl == 1 {
                            zone_lo_of(lp, e.cfg.pe2_pm * 1000)
                        } else {
                            e.zone_lo0
                        },
                        lp - mul_div(lp.abs(), e.cfg.jd_pm, 100_000) as i64,
                    );
                    let fire = jl[ei].step(&hi_of, &jp, (lp, set, t), band);
                    // TK-814 (`jv`, `jn`): пробой не «в хорошем виде» — сигнала линии нет, линия умерла; `pskip` по итогу проверки — зона `e` на минуте работает (уровень как R2)
                    let fire = fire.filter(|_| line_form_ok(sym, e.cfg, jl[ei].hit, t));
                    if e.cfg.pl == 1 {
                        pskip[ei] = fire.is_some() || jl[ei].act.is_some();
                    }
                    if forbidden || fq_dead || t < START_MIN {
                        jl[ei].act = None;
                        continue;
                    }
                    let Some(thr) = fire else {
                        continue;
                    };
                    // этапы 2–8 те же, что у кандидата зоны (без зоны и без счётчиков отсева)
                    let nv = i64::from(e.live[t - 1]);
                    let ok = e.coin_ok(sym, nv, (lv, seg), t)
                        && e.vx.is_none_or(|(v, cap)| {
                            let x = i64::from(v[t - 1]);
                            x >= 0 && x <= cap
                        })
                        && e.hour
                            .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw)
                        && sym.pq[t] - sym.pq[t - 60] >= e.cfg.t1h_u
                        && (e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u)
                        && (if e.cfg.fw_min > 0 {
                            fw_free
                                || diag.fw(fw_reject(
                                    sym,
                                    e.cfg,
                                    (set, lv.ext_at(seg)),
                                    s,
                                    lp,
                                    touched_at(e.cfg, last_touch, t),
                                    t,
                                ))
                        } else {
                            fresh_ok(sym, e.cfg, lv, s, lp, t)
                        })
                        && (!fq_on || fq_run >= cfg.fq_min)
                        && (e.cfg.ra_pm == 0
                            || lv.src != 0
                            || approach_pm(sym, s, t, e.cfg.ra_w).is_none_or(|a| a < e.cfg.ra_pm))
                        && weak_ok(sym, e, casc.get(ei), (s, lp, t), diag);
                    if ok {
                        outs[e.k].push(Cand {
                            t: t as u32,
                            level: li as u32,
                            lp,
                            far: far.unwrap_or(lp),
                            lx: thr,
                            pc: 0,
                            pa: thr - jtol(lp),
                            sw: tag,
                        });
                    }
                }
            }
            if sym.o[t] == 0 {
                continue;
            }
            let lp = s * price;
            let (hi, lo) = if s > 0 {
                (sym.h[t], sym.l[t])
            } else {
                (-sym.l[t], -sym.h[t])
            };
            if t >= START_MIN && !forbidden && fun.as_deref().is_some_and(|f| f.inside(t)) {
                if !f_alive {
                    f_first = t;
                }
                f_alive = true;
            }
            // TK-832 (`swb`, PS-1136): первая минута жизни рождённого уровня с high рамы не ниже `E + допуск прокола` — минута пробоя `E`; кандидат один, срабатывание — первая сделка
            // минуты не ближе допуска к `E` (фаза 1 по сделкам); правила монеты, оборота, часа и подхода — как у кандидата зоны, свежесть `fw` (правило подхода) не читается
            if swb_lv && !swb_done && t >= START_MIN && !forbidden {
                let thr = if bt {
                    lp + pierce_tol(sym.tick_at(t, true), lp)
                } else {
                    pk_thr
                };
                if hi >= thr {
                    swb_done = true;
                    for (ei, e) in em.iter().enumerate() {
                        let nv = i64::from(e.live[t - 1]);
                        if e.coin_ok(sym, nv, (lv, seg), t)
                            && e.vx.is_none_or(|(v, cap)| {
                                let x = i64::from(v[t - 1]);
                                x >= 0 && x <= cap
                            })
                            && e.hour
                                .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw)
                            && sym.pq[t] - sym.pq[t - 60] >= e.cfg.t1h_u
                            && (e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u)
                            && (!fq_on || fq_run >= cfg.fq_min)
                            && (e.cfg.ra_pm == 0
                                || approach_pm(sym, s, t, e.cfg.ra_w)
                                    .is_none_or(|a| a < e.cfg.ra_pm))
                            && weak_ok(sym, e, casc.get(ei), (s, lp, t), diag)
                        {
                            outs[e.k].push(Cand {
                                t: t as u32,
                                level: li as u32,
                                lp,
                                far: far.unwrap_or(lp),
                                lx: 0,
                                pc: 0,
                                pa: 0,
                                sw: tag,
                            });
                        }
                    }
                }
            }
            // TK-808 (`pl` 2, 3): порог первой пачки по цепи проторговки (минуты < t); годный порог выключает зону `e` задания на минуте
            if p_on && !swb_lv {
                for (ei, e) in em.iter().enumerate() {
                    if e.cfg.pl < 2 {
                        continue;
                    }
                    let ch = pch[ei];
                    let (ok, thr) = if e.cfg.pl == 2 {
                        let e2d = lot2_dist(lp, e.cfg.pe2_pm);
                        let th = place::share_thr(&ch, lp, e.cfg.pf_pct, e.cfg.pn_min, e2d);
                        (th.is_some(), th.unwrap_or(i64::MAX))
                    } else {
                        // `pl = 3`: порог (POC) — в фазе 2; кандидат — минута, дошедшая до верха цепи или до зоны `e` (откат при негодном POC)
                        (ch.ok(e.cfg.pn_min), ch.top.min(e.zone_lo0))
                    };
                    pskip[ei] = ok;
                    if !ok || t < START_MIN || forbidden || fq_dead || lo >= lp || hi < thr {
                        continue;
                    }
                    let touched = touched_at(e.cfg, last_touch, t);
                    let fq_ok = !fq_on || fq_run >= cfg.fq_min;
                    if pl_stages(sym, e, (lv, seg), (s, lp, t), touched, diag)
                        && fq_ok
                        && weak_ok(sym, e, casc.get(ei), (s, lp, t), diag)
                    {
                        outs[e.k].push(Cand {
                            t: t as u32,
                            level: li as u32,
                            lp,
                            far: far.unwrap_or(lp),
                            lx: if e.cfg.pl == 2 { thr } else { 0 },
                            pc: if e.cfg.pl == 3 {
                                ch.start as u32 + 1
                            } else {
                                0
                            },
                            pa: ch.top,
                            sw: tag,
                        });
                    }
                }
            }
            // минута ниже самой широкой зоны группы кандидата не даёт ни одному заданию
            if !swb_lv
                && t >= START_MIN
                && !forbidden
                && (sw || !fq_dead)
                && lo < lp
                && hi >= zone_min
            {
                for (ei, e) in em.iter().enumerate() {
                    // TK-808 (`pl`): у задания годный порог первой пачки (или `pz = 0`) — зона `e` на минуте не работает
                    if p_on && e.cfg.pl > 0 && (e.cfg.pz == 0 || pskip[ei]) {
                        continue;
                    }
                    // зона входа минуты: постоянная или от волатильности закрытой минутки `t−1` (`ev`); нет значения — кандидата нет
                    let zone_lo = match e.evol {
                        None => e.zone_lo0,
                        Some(v) => match e.cfg.zone_e8(i64::from(v[t - 1])) {
                            Some(dmax) => zone_lo_of(lp, dmax),
                            None => continue,
                        },
                    };
                    let nv = i64::from(e.live[t - 1]);
                    if hi >= zone_lo {
                        if let Some(f) = fun.as_deref_mut().filter(|f| f.inside(t)) {
                            // TK-749: этап минуты и маска несданных правил (условия те же, что в проверке ниже; без счётчиков)
                            let touched = touched_at(e.cfg, last_touch, t);
                            let (st, mk) = gate_stage(sym, e, lv, seg, (s, t, lp, nv), touched);
                            f_best = f_best.max(st);
                            f.seen_mask(&mut f_seen, mk);
                            if f_zone.is_none() {
                                f_zone = Some((t, mk));
                                f_zv = zone_vals(
                                    sym,
                                    e,
                                    (lv, seg),
                                    (s, t, lp, nv),
                                    (last_touch, zone_lo),
                                );
                            }
                        }
                    }
                    if hi >= zone_lo
                        && e.coin_ok(sym, nv, (lv, seg), t)
                        && e.vx.is_none_or(|(v, cap)| {
                            let x = i64::from(v[t - 1]);
                            x >= 0 && x <= cap
                        })
                        && e.hour
                            .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw)
                        && sym.pq[t] - sym.pq[t - 60] >= e.cfg.t1h_u
                        && (e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u)
                    {
                        let fresh = if e.cfg.fw_min > 0 {
                            fw_free
                                || diag.fw(fw_reject(
                                    sym,
                                    e.cfg,
                                    (lv.fresh_at(seg), lv.ext_at(seg)),
                                    s,
                                    lp,
                                    match e.cfg.ft {
                                        0 => true,
                                        2 => last_touch.is_some(),
                                        _ => last_touch.is_some_and(|m| m + e.cfg.fr_k >= t),
                                    },
                                    t,
                                ))
                        } else {
                            fresh_ok(sym, e.cfg, lv, s, lp, t)
                        };
                        // TK-761: проторговка у уровня (`fq`) и резкий подход (`ra`) — после прочих правил
                        let fresh = fresh
                            && {
                                let fq_ok = !fq_on || sw || fq_run >= cfg.fq_min;
                                if !fq_ok {
                                    diag.fq_reject[0] += 1;
                                    q_rej = true;
                                }
                                fq_ok
                            }
                            && (e.cfg.ra_pm == 0 || lv.src != 0 || {
                                let ok = approach_pm(sym, s, t, e.cfg.ra_w)
                                    .is_none_or(|a| a < e.cfg.ra_pm);
                                if !ok {
                                    diag.fq_reject[1] += 1;
                                }
                                ok
                            })
                            && weak_ok(sym, e, casc.get(ei), (s, lp, t), diag);
                        if fresh {
                            q_cand = true;
                            outs[e.k].push(Cand {
                                t: t as u32,
                                level: li as u32,
                                lp,
                                far: far.unwrap_or(lp),
                                lx: 0,
                                pc: 0,
                                pa: 0,
                                sw: tag,
                            });
                            // TK-775 (`P42_SW`): значения переключателей на кандидат-минуте
                            if sw {
                                swl.push(crate::breakout::switches::SwRec {
                                    level: li as u32,
                                    t: t as u32,
                                    wait: if lv.src != 0 {
                                        crate::breakout::switches::WAIT_SRC
                                    } else {
                                        t as i64 - lv.ext_at(seg) as i64
                                    },
                                    ra: crate::breakout::switches::ra_all(sym, s, t),
                                    fq: if lv.src != 0 { u16::MAX } else { fq_run as u16 },
                                    fq_dead,
                                });
                            }
                            // TK-754 (`P42_UNIVERSE`): запись кандидат-минуты с квантованным вектором правил
                            if let Some(f) = fun.as_deref_mut().filter(|f| f.uni_in(t)) {
                                crate::breakout::universe::note(
                                    f,
                                    li as u32,
                                    t as u32,
                                    e.k,
                                    || {
                                        crate::breakout::universe::quant(
                                            crate::breakout::universe::grids(),
                                            sym,
                                            e.cfg,
                                            (lv, seg),
                                            (s, t, lp, nv),
                                            last_touch,
                                        )
                                    },
                                );
                            }
                        } else {
                            diag.fr_rejected += 1;
                        }
                    }
                }
            }
            // TK-749: «тень» — минуты убитого (`forbidden`) уровня, прошедшие бы правила, не будь убийцы: сетап убит единственным убийцей, если тень дала бы кандидата
            if t >= START_MIN
                && forbidden
                && lo < lp
                && hi >= zone_min
                && fun.as_deref().is_some_and(|f| f.inside(t))
            {
                for e in &em {
                    let zone_lo = match e.evol {
                        None => e.zone_lo0,
                        Some(v) => match e.cfg.zone_e8(i64::from(v[t - 1])) {
                            Some(dmax) => zone_lo_of(lp, dmax),
                            None => continue,
                        },
                    };
                    if hi >= zone_lo {
                        let touched = touched_at(e.cfg, last_touch, t);
                        let nv = i64::from(e.live[t - 1]);
                        let (st, mk) = gate_stage(sym, e, lv, seg, (s, t, lp, nv), touched);
                        f_sh_best = f_sh_best.max(st);
                        if let Some(f) = fun.as_deref() {
                            f.seen_mask(&mut f_sh_seen, mk);
                        }
                    }
                }
            }
            if fw_on && hi >= touch_band(lp, t) {
                last_touch = Some(t);
            }
            if p_on {
                let set = lv.fresh_at(seg);
                for (ei, e) in em.iter().enumerate() {
                    if e.cfg.pl >= 2 {
                        let lim = place::band_lim(lp, e.cfg.ph_pm);
                        pch[ei].push(sym, s, (lp, lim, set), t);
                    }
                }
            }
            if fq_on {
                if t >= START_MIN && !forbidden && !fq_dead {
                    q_alive = true;
                }
                let (lim, after_set) = (fq_lim(lp), t >= lv.fresh_at(seg));
                fq_run = if after_set && fq_in_band(sym, s, lp, lim, t) {
                    (fq_run + 1).min(fq_cap)
                } else {
                    0
                };
                if fq_run >= cfg.fq_min && !forbidden && !fq_dead {
                    q_cons = true;
                }
                if after_set && !fq_dead && lp - s * sym.c[t] > lim {
                    fq_dead = true;
                    q_drift_first = !forbidden;
                }
            }
            // TK-669 (`fg`): откат на X NATR за уровень на минуте после приостановки — уровень возвращается к сигналам со следующей минуты
            if let Some(ts) = susp {
                let nv = i64::from(natr[t - 1]);
                if t > ts
                    && nv >= 0
                    && lo <= lp - mul_div(lp.abs(), nv * cfg.fg_m, SCALE * 1000) as i64
                {
                    susp = None;
                    forbidden = false;
                    pk_dead = false;
                    pend = None;
                    fg[3] += 1;
                }
            }
            if let Some(tc) = pend {
                if t - tc > cfg.r_min {
                    pend = None;
                }
            }
            if hi > lp && pend.is_none() {
                pend = Some(t);
            }
            if cfg.ban && !swb_lv && pend.is_some() && s * sym.c[t] < back {
                if cfg.fg_m > 0 && susp.is_none() {
                    susp = Some(t);
                    fg[2] += 1;
                }
                if !forbidden {
                    if let Some(tr) = trace.as_mut().filter(|_| tag.case == 0) {
                        tr.push((li as u32, t as u32, "ban"));
                    }
                }
                forbidden = true;
            }
            // §13.11 (`pk`): прокол цены версии больше чем на τ убивает уровень навсегда, со следующей минуты
            // TK-747 (`pp`, В-197): любой минутный прокол дальше допуска (1 шаг ≤ 0,05 %) — то же убийство, порог `lp + допуск`
            let pk_cut = if bt && cfg.lv.pp {
                lp + pierce_tol(sym.tick_at(t, true), lp)
            } else {
                pk_thr
            };
            if (cfg.lv.pk || cfg.lv.pp) && !pk_dead && hi > pk_cut {
                pk_dead = true;
                if !forbidden {
                    if f_pp.is_none() && fun.as_deref().is_some_and(|f| f.inside(t)) {
                        f_pp = Some(t);
                    }
                    diag.pk_minute_killed += n_jobs;
                    // TK-832 (`sw`): первый убийца уровня — минутный прокол; окно возврата разбирается после прохода уровня
                    if swm != 0 && tag.case == 0 && lv.src == 0 {
                        sw_pierce = Some((t, seg));
                    }
                    if let Some(tr) = trace.as_mut().filter(|_| tag.case == 0) {
                        tr.push((li as u32, t as u32, if cfg.lv.pp { "pp" } else { "pk" }));
                    }
                }
                if cfg.fg_m > 0 && susp.is_none() {
                    susp = Some(t);
                    fg[0] += 1;
                }
                forbidden = true;
            }
            // §13.13 (`pb`): сделка минуты на уровне или за ним (high ≥ цены версии) убивает уровень со следующей минуты
            if cfg.pb && !swb_lv && hi >= lp {
                if !forbidden {
                    diag.pb_killed += n_jobs;
                    if let Some(tr) = trace.as_mut().filter(|_| tag.case == 0) {
                        tr.push((li as u32, t as u32, "pb"));
                    }
                }
                if cfg.fg_m > 0 && susp.is_none() {
                    susp = Some(t);
                    fg[1] += 1;
                }
                forbidden = true;
            }
        }
        // TK-832 (`sw`): закол — возврат за `swr` минут, случай (б) / (в) / (а), глубина; рождённый уровень обходится после исходных
        if let Some((tp, sp)) = sw_pierce {
            swc[0] += 1;
            match sweep_scan(sym, lv, (sp, s, tp), cfg, natr, sw_piv.as_ref()) {
                SwOut::NoReturn => swc[1] += 1,
                SwOut::Mask => {
                    swc[2] += 1;
                    swc[6] += 1;
                }
                SwOut::Deep => {
                    swc[2] += 1;
                    swc[7] += 1;
                }
                SwOut::Late => {
                    swc[2] += 1;
                    swc[8] += 1;
                }
                SwOut::Spawn(b) => {
                    let (nl, tg) = *b;
                    swc[2] += 1;
                    swc[match tg.case {
                        1 => 3,
                        2 => 4,
                        _ => 5,
                    }] += 1;
                    spawned.push((li, nl, tg));
                }
            }
        }
        if fq_on && q_alive {
            let pierced = pk_dead || (lv.end != u32::MAX && matches!(lv.why, 2 | 3));
            let k = if q_cand {
                0
            } else if q_drift_first {
                3 + usize::from(!q_cons)
            } else if pierced {
                1 + usize::from(!q_cons)
            } else if q_rej {
                5
            } else {
                6
            };
            diag.fq_diag[k] += 1;
        }
        if let Some(f) = fun.as_deref_mut().filter(|_| f_alive) {
            let why = if lv.end != u32::MAX && f.inside(lv.end as usize) {
                lv.why
            } else {
                0
            };
            f.level_done(f_best, f_pp.is_some(), why);
            let ctx = (sym.name.as_str(), li, f_first, f_pp);
            f.rows.push(funnel::row(
                ctx,
                lv,
                (f_best, f_sh_best),
                (f_seen, f_sh_seen),
                f_zone.map(|z| (z.0, z.1, f_zv.as_str())),
            ));
        }
    }
    for e in &em {
        for (a, b) in fgc[e.k].iter_mut().zip(fg) {
            *a += b;
        }
    }
    if swm != 0 {
        // кандидат-минуты рождённых уровней — по первому заданию группы (состояние уровня у заданий группы одно)
        swc[9] = outs[em[0].k].iter().filter(|c| c.sw.case != 0).count() as u64;
        for (a, b) in diag.sw.iter_mut().zip(swc) {
            *a += b;
        }
    }
    crate::breakout::switches::flush(&sym.name, swl);
}

/// TK-808 (`pl` 2, 3): этапы 2–8 кандидата первой пачки — те же, что у кандидата линии `jw` (живость, сжатие, потолок, час, оборот, свежесть, подход);
/// `touched` — касание для `fw`. Проторговка `fq` — у вызывающего.
fn pl_stages(
    sym: &Sym,
    e: &Emit,
    (lv, seg): (&Level, usize),
    (s, lp, t): (i64, i64, usize),
    touched: bool,
    diag: &mut Diag,
) -> bool {
    let nv = i64::from(e.live[t - 1]);
    e.coin_ok(sym, nv, (lv, seg), t)
        && e.vx.is_none_or(|(v, cap)| {
            let x = i64::from(v[t - 1]);
            x >= 0 && x <= cap
        })
        && e.hour
            .is_none_or(|(hr, hw)| (t % 1440 + 1440 - hr) % 1440 < hw)
        && sym.pq[t] - sym.pq[t - 60] >= e.cfg.t1h_u
        && (e.cfg.t24_u == 0 || sym.pq[t] - sym.pq[t - 1440] >= e.cfg.t24_u)
        && (if e.cfg.fw_min > 0 {
            lv.src != 0
                || diag.fw(fw_reject(
                    sym,
                    e.cfg,
                    (lv.fresh_at(seg), lv.ext_at(seg)),
                    s,
                    lp,
                    touched,
                    t,
                ))
        } else {
            fresh_ok(sym, e.cfg, lv, s, lp, t)
        })
        && (e.cfg.ra_pm == 0
            || lv.src != 0
            || approach_pm(sym, s, t, e.cfg.ra_w).is_none_or(|a| a < e.cfg.ra_pm))
}
