//! Задания вселенной: ступени зоны `ZONES` поверх варианта (ослабленные пороги).

use super::{parse, FB, FK, ZONES};
use crate::breakout::params::{pm, SigCfg};
use crate::breakout::Side;
use anyhow::{bail, Result};

/// Задания вселенной: база `base` (структурные ключи — как в варианте), пороговые правила ослаблены до предела сетки, по заданию на ступень зоны.
pub fn jobs(base: &SigCfg, side: Side) -> Result<Vec<(SigCfg, Side)>> {
    if base.ev != 0 || base.vx_pm != 0 || base.hw_min != 0 {
        bail!("P42_UNIVERSE: ключи ev / vx / hw не поддерживаются (зона фиксированная, окна часа нет)");
    }
    Ok(ZONES
        .iter()
        .map(|z| {
            let mut c = base.clone();
            c.natr_min_pm = 0;
            c.nq = 0; // TK-756: сжатие NATR — оси вектора, не правило задания
            c.nr_m = 0;
            c.nb = 1440;
            c.t1h_u = 0;
            c.t24_u = 0;
            c.fw_min = 1;
            c.fr_k = FK;
            c.fr_b_pm = pm(parse(FB));
            c.fr_share = 0;
            c.ft = 0;
            c.fc = 0;
            c.track_pm = pm(2.0);
            c.e_pm = pm(parse(z));
            (c, side)
        })
        .collect())
}
