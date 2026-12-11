//! Ввод-вывод вселенной: записи кандидат-минут фазы 1 (`local`, `flush`), заголовки файлов, свободный порт страницы.

use super::coin::{HI, LO};
use super::ROWS;
use crate::breakout::funnel::FunLocal;
use crate::breakout::params::PortCfg;
use std::sync::atomic::Ordering::Relaxed;

/// Локальные записи монеты — в общие одним взносом.
pub fn flush(name: &str, l: &FunLocal) {
    if let (Some(v), Ok(mut r)) = (l.uni.as_ref(), ROWS.lock()) {
        if !v.is_empty() {
            r.push((name.to_string(), v.clone()));
        }
    }
}

/// Локальные записи прохода монеты (режим `P42_UNIVERSE` включён).
pub fn local() -> FunLocal {
    FunLocal::new_uni(LO.load(Relaxed), HI.load(Relaxed))
}

/// Портфель без ограничений: каждый сигнал — независимая сделка (нет `busy`, паузы, потолка, расхода уровня).
pub fn free_port(base: &PortCfg) -> PortCfg {
    PortCfg {
        cool_min: 0,
        m_stops: usize::MAX,
        mm_min: 0,
        s_glob: usize::MAX,
        ww_min: 0,
        p: usize::MAX,
        reentry: 2,
        zn: 0,
        sre: 0,
        srm: 0,
        busy: false,
        pr: 0,
        pw_ms: 0,
        upr: None,
        ..base.clone()
    }
}

/// Строка вселенной: `sym,level,t,sig_ms,zmask,kmask,q0..q9,entry_ms,exit_ms,entry_px,kind,takes,net,dist`.
pub const ROW_HEADER: &str = "sym,level,t,sig_ms,zmask,kmask,natr,t1h,t24,wait,share,touch,close,r24,r72,rlife,entry_ms,exit_ms,entry_px,kind,takes,net,dist\n";
/// Сетап: `sym,level,first_t,n_cand,n_sig,n_sim,n_front,q0..q9` — вектор на первой минуте в зоне (самая широкая ступень); `n_sim` — сигналов, по которым моделировалась сделка.
pub const SETUP_HEADER: &str =
    "sym,level,first_t,n_cand,n_sig,n_sim,n_front,natr,t1h,t24,wait,share,touch,close,r24,r72,rlife\n";
