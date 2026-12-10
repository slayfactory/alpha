//! Расчёт сделки: издержки, фандинг, итог (`settle_tick`, `TickTrade`).

use super::plan::{TLeg, TickOut};
use super::run::LadStep;
use super::DAY_MS;
use crate::breakout::costs::leg_fee_bps;
use crate::breakout::data::{Sym, HALF_DAYS, MIN_MS, START_DAY};
use crate::breakout::orders::OrdEv;
use crate::breakout::portfolio::Settled;
use crate::breakout::trade::ExitKind;
use crate::breakout::Side;

/// Деньги сделки (как `portfolio::settle`, но по времени сделок): валовая, комиссии, фандинг, суточные приращения. Лот размера `notional` (мкУЕ;
/// §13.19 — два входа по 50 %; вся ставка — `NOTIONAL_U`); `entry_taker = false` — лимитный вход (§13.28, мейкер).
pub fn settle_tick(
    sym: &Sym,
    side: Side,
    tr: &TickOut,
    notional: i64,
    entry_taker: bool,
) -> Settled {
    let s = side.s() as f64;
    let e = tr.entry_px as f64;
    let n0 = notional as f64 / 1e6;
    let mut flows: Vec<(i64, f64)> = Vec::new();
    let entry_fee = n0 * leg_fee_bps(entry_taker) / 1e4;
    flows.push((tr.entry_ms, -entry_fee));
    let mut gross = 0.0;
    let mut fees = entry_fee;
    for leg in &tr.legs {
        let u = leg.u as f64 / 1e6;
        let g = u * s * (leg.px - tr.entry_px) as f64 / e;
        let fee = u * (leg.px as f64 / e) * leg_fee_bps(!leg.maker) / 1e4;
        gross += g;
        fees += fee;
        flows.push((leg.ms, g - fee));
    }
    // фандинг: вход строго раньше момента выплаты, выход строго позже
    let mut funding = 0.0;
    for f in &sym.fund {
        let fms = i64::from(f.min) * MIN_MS;
        if !(fms > tr.entry_ms && fms < tr.exit_ms) {
            continue;
        }
        let closed: i64 = tr.legs.iter().filter(|l| l.ms < fms).map(|l| l.u).sum();
        let rem = (notional - closed) as f64 / 1e6;
        let pay = -s * (f.rate_e8 as f64 / 1e8) * rem * (f.mark as f64 / e);
        funding += pay;
        flows.push((fms, pay));
    }
    let g0 = (tr.entry_ms / DAY_MS) as usize;
    let g1 = (tr.exit_ms / DAY_MS) as usize;
    let d_entry = g0 - START_DAY;
    let mut prev = 0.0;
    let mut daily = Vec::new();
    for g in g0..=g1 {
        let b = (g as i64 + 1) * DAY_MS;
        let realized: f64 = flows.iter().filter(|(m, _)| *m < b).map(|(_, v)| v).sum();
        let unreal = if tr.exit_ms < b {
            0.0
        } else {
            let closed: i64 = tr.legs.iter().filter(|l| l.ms < b).map(|l| l.u).sum();
            let rem = (notional - closed) as f64 / 1e6;
            let mk = tr
                .marks
                .iter()
                .find(|(d, _)| *d == g)
                .map_or(tr.entry_px, |(_, p)| *p);
            rem * s * (mk - tr.entry_px) as f64 / e
        };
        let cum = realized + unreal;
        let d = g - START_DAY;
        let attr = if d_entry < HALF_DAYS {
            d.min(HALF_DAYS - 1)
        } else {
            d
        };
        daily.push((attr, cum - prev));
        prev = cum;
    }
    Settled {
        gross,
        fees,
        funding,
        daily,
    }
}

#[derive(Debug, Clone)]
pub struct TickTrade {
    pub sym: u16,
    pub level: u32,
    pub sig_ms: i64,
    pub sig_min: u32,
    pub entry_ms: i64,
    pub exit_ms: i64,
    pub entry_px: i64,
    pub kind: ExitKind,
    pub takes: u32,
    pub gross: f64,
    pub fees: f64,
    pub funding: f64,
    pub net: f64,
    /// Ноги сделки (тейки и остаток), NATR выхода (e8) и расстояние сигнала до уровня (×1e8) — для диагностики.
    pub legs: Vec<TLeg>,
    pub natr_e8: i64,
    pub dist: u32,
    /// §13.13: сигнал помечен `ap = 2` (цена пришла в зону сверху).
    pub ws: bool,
    /// §13.16 (только при `ew > 0`): вход прежней модели для этого сигнала — (время мс от 01.09, цена ×1e8 с проскальзыванием).
    pub old_entry: Option<(i64, i64)>,
    /// §13.19 (`e2`): второй лот (свой вход, ноги, выход); `entry_ms`, `entry_px`, `legs` выше — лот 1, `exit_ms` — последний выход.
    pub lot2: Option<TickOut>,
    /// §13.19: вид выхода лота 1 (при `lot2` поле `kind` — вид сделки целиком).
    pub kind1: ExitKind,
    /// v22 (`tl`): приказ трейла лота 1 — (мс срабатывания, настоящая цена ×1e8); `None` — приказа не было.
    pub tl: Option<(i64, i64)>,
    /// TK-676 (`vf`): расстояние стопа от волатильности, тысячные процента цены входа; −1 — стопа нет или нет значения источника (остался жёсткий `s`).
    pub vd_pm: i64,
    /// TK-677: чистый P&L лота 1 при включённом втором входе (лот 2 — `net − net1`); `None` — позиция одним лотом.
    pub net1: Option<f64>,
    /// TK-743 (`--keep-orders`): все заявки сделки — входы (`e1`, `e2`) и выходы лотов (тейки, стоп, правила); без ключа пуст.
    pub ord: Vec<OrdEv>,
    /// TK-773b (`jw`): сделка по сигналу линии — порог срабатывания (настоящая цена ×1e8; 0 — сигнал зоны); лот 1 — лот линии, `lot2` — e2, `lot3` — e1 (условный на краю зоны).
    pub line_px: i64,
    pub lot3: Option<TickOut>,
    /// TK-953 (`x2`): the money (net, as `net`) of lot 2 and of lot 3 (the add-on lot); `None` — `x2` off.
    pub x2net: Option<[f64; 2]>,
    /// TK-773 (`zn`): номер попытки по уровню (1, 2); без `zn` всегда 1.
    pub att: u8,
    /// TK-808 (`gk`): ступени 2…K лесенки первой пачки (ступень 1 — лот 1); без `gk` пуст.
    pub lad: Vec<LadStep>,
    /// TK-936 (`lq`): the parts of the entry ladder (filled or not, with the money of each filled part); without `lq` empty.
    pub lq: Vec<super::ladder::LqRow>,
    /// TK-968 (`xbe`): the fate of the row per lot (lot 1, lot 2, add-on lot) as `TickOut::xbe`; `None` — `xbe` off.
    pub xbe: Option<[u8; 3]>,
}
