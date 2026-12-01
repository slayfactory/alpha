//! TK-806 (аудит TK-762 D3): «золото» отпечатка параметров. Строка — `meta.json params` живого бинаря 82b36f288 (ещё на `Debug`) для варианта
//! без ключей (`Params::base()`), снята гейтом `/data/p42-tk806/gate-b/gold`. Отпечаток — ключ сверки прогонов: строка меняется только осознанно.

use super::fingerprint::fingerprint;
use super::params::{parse_variant, Params};

const GOLD_BASE: &str = "Params { sig: SigCfg { lv: LevelCfg { tf_min: 60, k: 2, d_pm: 500, n: 2, tau_pm: 200, l_days: 7, pk: false }, natr_p: 30, natr_min_pm: 400, t1h_u: 50000000000, t24_u: 0, track_pm: 2000, e_pm: 300, color: true, f_pm: 100, r_min: 15, ban: true, ap: 0, pb: false, fr_h_min: 0, fr_k: 120, fr_share: 0, fr_b_pm: 500 }, exit: ExitCfg { natr_p: 30, n_tp: 8, t_low_m: 1000, t_high_m: 5000, q_pct: 50, be: true, a_m: 2000, r_m: 2000, s_pm: 5000, slip_bps: 1, best_order: false, lat_ms: 0, lat_exit_ms: 0, tp_gamma_m: 1000, tp_kappa_m: 0, natr_src: 0, ent_w_ms: 0, ent_x_bp: 0, ls_m: 0, tx_min: 0, tx_x_pm: 0, rt_f_pm: 0, rt_s: 0, be_mode: 0, e2_pm: 0, sn_m: 0, sg: 0, sb_m: 0, sr_m: 0, sd_m: 0, tj_m: 0, tl: 0 }, port: PortCfg { cool_min: 5, m_stops: 3, mm_min: 60, s_glob: 4, w_min: 10, ww_min: 60, p: 3, reentry: 0, busy: true }, filt: FilterCfg { name: \"\", hi: None, v: None } }";

#[test]
fn base_fingerprint_matches_the_live_binary_string() {
    assert_eq!(fingerprint(&Params::base()), GOLD_BASE);
    let (_, p) = parse_variant("x").expect("разбор");
    assert_eq!(fingerprint(&p), GOLD_BASE);
}
