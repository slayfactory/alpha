//! TK-812 (шаг 0, `P42_PDIAG=1`): описательная выписка на минуте сигнала каждой сделки варианта — без P&L, ключи прогона не меняются.
//! Файл `<side>-pdiag.csv`: цепь проторговки (`place::PChain::back`) и её высота при полосе `ph` 0,5 / 1 / 2 %, POC цепи (`pv = 0,05 %`, сделки `[начало, t)`),
//! наклонная линия первой пачки `pl = 1` (ключи линии варианта, полоса от края `e2` до `jd`; повтор шагов `JLine` от рождения уровня — без сброса на
//! запрещённых минутах движка), ступени каскада (`weak_at`, умолчания TK-811) и нога с объёмом (`ow = 60`, `ob = 30`: отношение ×1000, ход ноги).
//! Нужна для выбора умолчаний `pn`, `ph` до предрегистрации (карточка TK-812). Не горячий путь: один раз на сделку на выходе.
//! TK-813 (шаг 0 покрытия линией): `P42_PDIAG_J="jk,jg,ja,jx,jd,jt;…"` (`jx`, `jd` — в %) — столбцы `line_j0…` для каждого набора ключей линии
//! (тот же повтор `JLine`, полоса от края `e2` до `jd` набора); без переменной столбцов нет. Столбцы `why_j0…` — воронка линии набора:
//! `10·why + died` (`JLine::why`, `JLine::died` к минуте сигнала).

use crate::breakout::data::{Sym, SCALE};
use crate::breakout::jline::{JLine, JPar};
use crate::breakout::levels::{build_levels_tracked, pierce_tol};
use crate::breakout::params::Params;
use crate::breakout::place::{band_lim, bin_w, PChain, Prof};
use crate::breakout::tick::{approach_pm, mul_div, TickResult, TradeSrc};
use crate::breakout::Side;
use anyhow::Result;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// Полосы проторговки шага 0, тысячные процента: 0,5 / 1 / 2 % (`ph ≤ track = 2`).
pub const PH_PM: [i64; 3] = [500, 1000, 2000];
/// Корзина POC шага 0, тысячные процента (`pv` умолчание 0,05 %).
const PV_PM: i64 = 50;

/// Расстояние `d` от уровня `lp` в тысячных процента (0,1 bps).
fn pm_of(d: i64, lp: i64) -> i64 {
    (i128::from(d) * 100_000 / i128::from(lp.abs().max(1))) as i64
}

/// Ключи линии: `jk`, `jg`, `ja` (мин), `jx` (тысячные %/ч), `jd` (тысячные %), `jt` (мин в баре).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JKeys(pub usize, pub usize, pub usize, pub i64, pub i64, pub usize);

/// `P42_PDIAG_J`: наборы ключей линии через `;`, поля через `,` (`jx`, `jd` — %); ошибка разбора — пусто.
pub fn parse_jsets(v: &str) -> Vec<JKeys> {
    let one = |x: &str| -> Option<JKeys> {
        let f: Vec<&str> = x.split(',').map(str::trim).collect();
        if f.len() != 6 {
            return None;
        }
        let pm = |z: &str| z.parse::<f64>().ok().map(|v| (v * 1000.0).round() as i64);
        Some(JKeys(
            f[0].parse().ok()?,
            f[1].parse().ok()?,
            f[2].parse().ok()?,
            pm(f[3])?,
            pm(f[4])?,
            f[5].parse().ok()?,
        ))
    };
    v.split(';')
        .filter(|x| !x.trim().is_empty())
        .map(one)
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}

/// Линия `pl = 1` на минуте `t`: повтор шагов `JLine` с рождения уровня по версиям цены; `Some(расстояние линии от уровня)` — линия есть (активна или сработала на `t`);
/// второе — воронка `10·why + died` (`JLine`).
fn line_at(
    sym: &Sym,
    (p, jk): (&Params, JKeys),
    s: i64,
    lv: &crate::breakout::levels::Level,
    t: usize,
) -> (Option<i64>, u16) {
    let hi_of = |m: usize| (sym.o[m] != 0).then(|| if s > 0 { sym.h[m] } else { -sym.l[m] });
    let zone_lo_of = |lp: i64, dmax: i64| lp - mul_div(lp.abs(), dmax + 1, SCALE) as i64 - 1;
    let tick = sym.tick();
    let mut jl = JLine::default();
    let mut seg = 0;
    let mut out = None;
    for m in lv.born as usize..=t {
        while seg + 1 < lv.segs.len() && lv.segs[seg + 1].0 as usize <= m {
            seg += 1;
        }
        let lp = s * lv.segs[seg].1;
        let jp = JPar {
            k: jk.0,
            g: jk.1,
            a: jk.2,
            x_pm: jk.3,
            tol: pierce_tol(tick, lp),
            n: jk.5,
        };
        let band = (
            zone_lo_of(lp, p.exit.e2_pm * 1000),
            lp - mul_div(lp.abs(), jk.4, 100_000) as i64,
        );
        let fire = jl.step(&hi_of, &jp, (lp, lv.fresh_at(seg), m), band);
        if m == t {
            out = fire
                .map(|th| lp - th)
                .or_else(|| jl.act.map(|ln| lp - ln.at(t)));
        }
    }
    (out, u16::from(jl.why) * 10 + u16::from(jl.died))
}

/// `P42_PDIAG=1`: строка на сделку — см. шапку модуля.
pub(crate) fn write_pdiag(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    p: &Params,
    src: &dyn TradeSrc,
    r: &TickResult,
) -> Result<()> {
    let s = side.s();
    let mut cache: HashMap<u16, Vec<crate::breakout::levels::Level>> = HashMap::new();
    let mut t = String::from("sym,level,sig_min,sig_ms,entry_ms,set,born");
    for ph in PH_PM {
        let _ = write!(t, ",n{ph},h{ph}_pm,poc{ph}_pm");
    }
    t.push_str(",line_pm,casc_k,vol_m,leg_pm");
    let jsets = std::env::var("P42_PDIAG_J")
        .map(|v| parse_jsets(&v))
        .unwrap_or_default();
    for i in 0..jsets.len() {
        let _ = write!(t, ",line_j{i}");
    }
    for i in 0..jsets.len() {
        let _ = write!(t, ",why_j{i}");
    }
    t.push('\n');
    let own = JKeys(
        p.sig.jk,
        p.sig.jg_min,
        p.sig.ja_min,
        p.sig.jx_pm,
        p.sig.jd_pm,
        p.sig.jt,
    );
    let mut wk = p.sig.clone();
    wk.kc = 1;
    wk.ov_m = 1000;
    wk.om_pm = 0;
    for x in &r.trades {
        let sym = &syms[x.sym as usize];
        let levels = cache
            .entry(x.sym)
            .or_insert_with(|| build_levels_tracked(sym, &p.sig.lv, side, true));
        let lv = &levels[x.level as usize];
        let tm = x.sig_min as usize;
        let si = lv
            .segs
            .iter()
            .rposition(|(m, _)| *m as usize <= tm)
            .unwrap_or(0);
        let lp = s * lv.segs[si].1;
        let set = lv.fresh_at(si);
        let _ = write!(
            t,
            "{},{},{},{},{},{set},{}",
            sym.name, x.level, x.sig_min, x.sig_ms, x.entry_ms, lv.born
        );
        for ph in PH_PM {
            let ch = PChain::back(sym, s, (lp, band_lim(lp, ph), set), tm);
            let (h, poc) = if ch.n == 0 {
                (-1, -1)
            } else {
                let mut pr = Prof::new(bin_w(lp, PV_PM, sym.tick()), ch.start);
                for d in ch.start / 1440..=tm.saturating_sub(1) / 1440 {
                    pr.add_day(src.qty_day(&sym.name, d).as_deref(), d, s, lp, tm);
                }
                let poc = pr.thr(lp, 0).map_or(-1, |th| pm_of(lp - th, lp));
                (pm_of(lp - ch.top, lp), poc)
            };
            let _ = write!(t, ",{},{h},{poc}", ch.n);
        }
        let line = line_at(sym, (p, own), s, lv, tm)
            .0
            .map_or(-1, |d| pm_of(d, lp));
        let (_, k, v) = crate::breakout::weak::weak_at(sym, &wk, s, (lp, set), tm);
        let leg = if tm >= wk.ob_min {
            approach_pm(sym, s, tm - wk.ob_min, wk.ow_min)
                .map_or("na".to_string(), |a| a.to_string())
        } else {
            "na".into()
        };
        let _ = write!(t, ",{line},{k},{v},{leg}");
        let mut why = Vec::with_capacity(jsets.len());
        for &jk in &jsets {
            let (l, w) = line_at(sym, (p, jk), s, lv, tm);
            let _ = write!(t, ",{}", l.map_or(-1, |d| pm_of(d, lp)));
            why.push(w);
        }
        for w in why {
            let _ = write!(t, ",{w}");
        }
        t.push('\n');
    }
    fs::write(dir.join(format!("{}-pdiag.csv", side.name())), t)?;
    Ok(())
}
