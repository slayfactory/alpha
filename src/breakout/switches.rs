//! TK-775 (`P42_SW=1`): переключатели правил входа на «Сделках» (:8090). Один прогон движка с ослабленными правилами-переключателями — окно от пивота
//! (`fw`/`fx` → `fw = 1`, `fx = 0`), резкий подход (`ra` → 0), проторговка (`fq` → 0; цепь и отрыв ведутся в полосе `fqb` без отсева) — и на каждом сигнале
//! значения этих правил (минут от постановки, подход за `RAW` минут, длина цепи проторговки, отрыв). Портфель: (1) обычный — по сигналам, сданным при своих значениях
//! ключей варианта (файлы прогона те же, что у прогона без `P42_SW`); (2) без ограничений — независимый исход каждого сигнала (`<сторона>-sw.csv`). Браузер отбирает сигналы
//! по любым значениям переключателей и сам ведёт портфель (`busy`, пауза монеты, общая пауза, потолок `p`) — движок не нужен. Без `P42_SW` движок не меняется ни на байт.

use super::data::{Sym, START_DAY};
use super::params::{Params, PortCfg};
use super::tick::{approach_pm, TSig, TickResult, DAY_MS};
use super::trade::ExitKind;
use super::universe::free_port;
use super::Side;
use anyhow::{bail, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering::Relaxed};
use std::sync::Mutex;

/// Окна резкого подхода, минуты (ключ `raw`).
pub const RAW: [usize; 4] = [5, 15, 30, 60];
/// Предел длины цепи проторговки, минуты (ключ `fq`).
pub const FQ_CAP: usize = 240;
/// Полоса проторговки по умолчанию, тысячные % (ключ `fqb`; у варианта с `fq > 0` — его `fqb`).
pub const FQB_DEF_PM: i64 = 2000;
/// Минут от постановки у уровней источника (`src ≠ 0`, окно не проверяется).
pub const WAIT_SRC: i64 = -1;
/// Нет значения подхода.
pub const NO_RA: i64 = i64::MIN;

static ON: AtomicBool = AtomicBool::new(false);
static FQB: AtomicI64 = AtomicI64::new(FQB_DEF_PM);
static RECS: Mutex<Vec<(String, Vec<SwRec>)>> = Mutex::new(Vec::new());

/// Значения переключателей на кандидат-минуте `(level, t)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwRec {
    pub level: u32,
    pub t: u32,
    /// `t − постановка версии цены` (`Level::fresh_at`), минуты; `WAIT_SRC` — уровень источника.
    pub wait: i64,
    /// Подход `approach_pm` за `RAW[k]` минут, тысячные %; `NO_RA` — нет значения.
    pub ra: [i64; 4],
    /// Длина цепи проторговки (не больше `FQ_CAP`), конец — минута `t − 1`; `u16::MAX` — уровень источника.
    pub fq: u16,
    /// Отрыв был (уровень убит правилом `fq` любого порога).
    pub fq_dead: bool,
}

/// Значения ключей-переключателей варианта (как в строке движка).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Live {
    pub fw: usize,
    pub fx: usize,
    pub ra_pm: i64,
    pub ra_w: usize,
    pub fq: usize,
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

/// Полоса проторговки режима, тысячные %.
pub fn fqb_pm() -> i64 {
    FQB.load(Relaxed)
}

/// Включает режим: ключи-переключатели варианта ослаблены, их значения — `Live`.
pub fn init(vs: &mut [(String, Params)]) -> Result<Live> {
    let (live, fqb) = relax(vs)?;
    if let Some(b) = fqb {
        FQB.store(b, Relaxed);
    }
    ON.store(true, Relaxed);
    Ok(live)
}

/// Ослабление ключей варианта без включения режима (глобальные `ON`/`FQB` не трогает — тесты в одном процессе): `Live` и полоса `fqb`, если `fq > 0`.
pub(super) fn relax(vs: &mut [(String, Params)]) -> Result<(Live, Option<i64>)> {
    if vs.len() != 1 {
        bail!("P42_SW: один вариант");
    }
    let p = &mut vs[0].1;
    let s = &mut p.sig;
    if s.fw_min == 0 {
        bail!("P42_SW: нужен fw > 0 (окно от пивота — часть правила fw)");
    }
    if s.ra_w != 0 && !RAW.contains(&s.ra_w) {
        bail!("P42_SW: raw ∈ {RAW:?}");
    }
    if s.fq_min > FQ_CAP {
        bail!("P42_SW: fq ≤ {FQ_CAP}");
    }
    let pc = &p.port;
    if pc.pr != 0 || pc.pw_ms != 0 || p.ek != 0 || p.xb != 0 || p.mk != 0 || p.exit.e1t != 0 {
        bail!("P42_SW: портфель браузера — без pr, pw, ek, xb, mk, e1t");
    }
    // TK-773b: сигналы линии (`jw`) идут мимо переключателей (свои `fq`, без записи SwRec)
    if s.kc != 0 || s.ov_m != 0 {
        bail!("P42_SW: без kc, ov (слабый пробой на переключатели не разложен)");
    }
    if s.jw_pct != 0 || s.pl != 0 || p.exit.gk != 0 || p.exit.e1b_pm != 0 {
        bail!("P42_SW: без jw, pl, gk, e1b (линия, место, лесенка и части первой пачки на переключатели не разложены)");
    }
    let live = Live {
        fw: s.fw_min,
        fx: s.fx_min,
        ra_pm: s.ra_pm,
        ra_w: s.ra_w,
        fq: s.fq_min,
    };
    let fqb = (s.fq_min > 0).then_some(s.fq_b_pm);
    s.fw_min = 1;
    s.fx_min = 0;
    s.ra_pm = 0;
    s.ra_w = 0;
    s.fq_min = 0;
    s.fq_b_pm = 0;
    Ok((live, fqb))
}

/// Записи кандидат-минут одной монеты — в общие.
pub fn flush(name: &str, v: Vec<SwRec>) {
    if v.is_empty() {
        return;
    }
    if let Ok(mut r) = RECS.lock() {
        r.push((name.to_string(), v));
    }
}

/// Значения подхода за окна `RAW` на минуте `t`.
pub fn ra_all(sym: &Sym, s: i64, t: usize) -> [i64; 4] {
    RAW.map(|w| approach_pm(sym, s, t, w).unwrap_or(NO_RA))
}

/// Сигнал сдаёт переключатели при значениях `lv` (те же условия, что `fresh_fw_ok` (окно), `ra`, `fq` движка).
pub fn pass(r: &SwRec, lv: &Live) -> bool {
    if r.wait == WAIT_SRC {
        return true;
    }
    let w = r.wait;
    if w < lv.fw as i64 || (lv.fx > 0 && w > lv.fx as i64) {
        return false;
    }
    if lv.fq > 0 && (r.fq_dead || usize::from(r.fq) < lv.fq) {
        return false;
    }
    if lv.ra_pm != 0 {
        let k = RAW.iter().position(|&x| x == lv.ra_w).unwrap_or(0);
        if r.ra[k] != NO_RA && r.ra[k] >= lv.ra_pm {
            return false;
        }
    }
    true
}

/// Карта записей: (монета, уровень, минута) → значения.
pub fn take(syms: &[Sym]) -> HashMap<(u16, u32, u32), SwRec> {
    let ix: HashMap<&str, u16> = syms
        .iter()
        .enumerate()
        .map(|(i, s)| (s.name.as_str(), i as u16))
        .collect();
    let mut m = HashMap::new();
    if let Ok(mut r) = RECS.lock() {
        for (n, v) in r.drain(..) {
            let Some(&si) = ix.get(n.as_str()) else {
                continue;
            };
            for x in v {
                m.insert((si, x.level, x.t), x);
            }
        }
    }
    m
}

/// Сигналы, сданные при своих значениях ключей (вход обычного портфеля).
pub fn live_sigs(sigs: &[TSig], m: &HashMap<(u16, u32, u32), SwRec>, lv: &Live) -> Vec<TSig> {
    sigs.iter()
        .filter(|s| m.get(&(s.sym, s.level, s.t)).is_some_and(|r| pass(r, lv)))
        .copied()
        .collect()
}

/// Портфель без ограничений (независимый исход каждого сигнала) — тот же, что у вселенной TK-754.
pub fn free(base: &PortCfg) -> PortCfg {
    free_port(base)
}

/// Заголовок `<сторона>-sw.csv`: сигнал (порядок движка `ms, dist, si, level`), значения переключателей, исход сделки без ограничений портфеля.
pub const HEADER: &str = "sym,si,level,t,sig_ms,dist,day,wait,ra5,ra15,ra30,ra60,fq,fqd,entry_ms,exit_ms,entry_px_e8,kind,hard,takes,gross,fees,funding,net\n";

/// `<сторона>-sw.csv` и `<сторона>-sw-live.json` (значения ключей и портфель варианта).
pub fn write(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    p: &Params,
    lv: &Live,
    m: &HashMap<(u16, u32, u32), SwRec>,
    fr: &TickResult,
) -> Result<()> {
    let mut t = String::from(HEADER);
    let mut tr: Vec<_> = fr.trades.iter().collect();
    tr.sort_unstable_by_key(|x| (x.sig_ms, x.dist, x.sym, x.level));
    for x in tr {
        let sig_t = x.sig_min;
        let Some(r) = m.get(&(x.sym, x.level, sig_t)) else {
            bail!(
                "P42_SW: нет значений у сигнала {} {} {sig_t}",
                x.sym,
                x.level
            );
        };
        let _ = writeln!(
            t,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6}",
            syms[x.sym as usize].name,
            x.sym,
            x.level,
            sig_t,
            x.sig_ms,
            x.dist,
            x.entry_ms / DAY_MS - START_DAY as i64,
            r.wait,
            opt(r.ra[0]),
            opt(r.ra[1]),
            opt(r.ra[2]),
            opt(r.ra[3]),
            r.fq,
            u8::from(r.fq_dead),
            x.entry_ms,
            x.exit_ms,
            x.entry_px,
            x.kind.name(),
            u8::from(x.kind == ExitKind::HardStop),
            x.takes,
            x.gross,
            x.fees,
            x.funding,
            x.net
        );
    }
    fs::write(dir.join(format!("{}-sw.csv", side.name())), t)?;
    let pc = &p.port;
    let j = serde_json::json!({
        "live": {"fw": lv.fw, "fx": lv.fx, "ra": lv.ra_pm as f64 / 1000.0, "raw": lv.ra_w, "fq": lv.fq},
        "fqb": fqb_pm() as f64 / 1000.0,
        "raw": RAW,
        "fq_cap": FQ_CAP,
        "port": {"cool_min": pc.cool_min, "m_stops": pc.m_stops, "mm_min": pc.mm_min, "s_glob": pc.s_glob, "w_min": pc.w_min,
                 "ww_min": pc.ww_min, "p": pc.p, "reentry": pc.reentry, "busy": pc.busy, "zn": pc.zn},
    });
    fs::write(
        dir.join(format!("{}-sw-live.json", side.name())),
        serde_json::to_string(&j)?,
    )?;
    Ok(())
}

fn opt(v: i64) -> String {
    if v == NO_RA {
        String::new()
    } else {
        v.to_string()
    }
}
