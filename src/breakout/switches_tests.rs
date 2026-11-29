//! TK-775: тесты переключателей правил входа (`P42_SW`).

use super::params::parse_variant;
use super::switches::{pass, relax, Live, SwRec, NO_RA, WAIT_SRC};

fn rec(wait: i64, ra15: i64, fq: u16, fq_dead: bool) -> SwRec {
    SwRec {
        level: 0,
        t: 0,
        wait,
        ra: [NO_RA, ra15, NO_RA, NO_RA],
        fq,
        fq_dead,
    }
}

const LIVE: Live = Live {
    fw: 30,
    fx: 300,
    ra_pm: 0,
    ra_w: 0,
    fq: 0,
};

#[test]
fn window_from_pivot_is_fw_to_fx_inclusive() {
    assert!(!pass(&rec(29, NO_RA, 0, false), &LIVE));
    assert!(pass(&rec(30, NO_RA, 0, false), &LIVE));
    assert!(pass(&rec(300, NO_RA, 0, false), &LIVE));
    assert!(!pass(&rec(301, NO_RA, 0, false), &LIVE));
    // fx = 0 — без верхней границы; уровень источника — окно не проверяется
    assert!(pass(&rec(10_000, NO_RA, 0, false), &Live { fx: 0, ..LIVE }));
    assert!(pass(&rec(WAIT_SRC, NO_RA, 0, false), &LIVE));
}

#[test]
fn sharp_approach_and_consolidation_like_engine() {
    let ra = Live {
        ra_pm: 3000,
        ra_w: 15,
        ..LIVE
    };
    assert!(pass(&rec(60, 2999, 0, false), &ra));
    assert!(!pass(&rec(60, 3000, 0, false), &ra));
    assert!(pass(&rec(60, NO_RA, 0, false), &ra)); // нет значения — сдан (как `is_none_or`)
    let fq = Live { fq: 30, ..LIVE };
    assert!(pass(&rec(60, NO_RA, 30, false), &fq));
    assert!(!pass(&rec(60, NO_RA, 29, false), &fq));
    assert!(!pass(&rec(60, NO_RA, 240, true), &fq)); // отрыв убил уровень
    assert!(pass(&rec(60, NO_RA, 0, true), &LIVE)); // fq выкл. — отрыв не важен
}

#[test]
fn init_relaxes_switch_keys_and_keeps_live_values() {
    let mut vs = vec![parse_variant("k1 fh=0 fw=30 ft=0 fm=0 fc=0 fx=300 raw=15 ra=3").unwrap()];
    // `relax`, не `init`: `init` включает глобальный режим на весь процесс тестов и ломает прочие (fq_tests и др.)
    let (lv, fqb) = relax(&mut vs).unwrap();
    assert_eq!(fqb, None);
    assert_eq!(
        lv,
        Live {
            fw: 30,
            fx: 300,
            ra_pm: 3000,
            ra_w: 15,
            fq: 0
        }
    );
    let s = &vs[0].1.sig;
    assert_eq!(
        (s.fw_min, s.fx_min, s.ra_pm, s.ra_w, s.fq_min),
        (1, 0, 0, 0, 0)
    );
}
