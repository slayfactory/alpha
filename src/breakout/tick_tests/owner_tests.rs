//! Tests of TK-747 (В-194, В-195, В-196): keys `lm` (level without averaging, the nearest pivot), `lz` (zakol (a stab through the level) of two pivots), `pp` (any pierce), `fw` (owner freshness). Keys off — levels and candidates as before.

use super::*;
use crate::breakout::fingerprint::{fingerprint, sig_text};
use crate::breakout::levels::build_levels_tracked;
use crate::breakout::params::{parse_variant, SigCfg};
use crate::breakout::sigcache::cfg_key_text;
use crate::breakout::tests::{bars_world, HB};
use crate::breakout::tick::{fresh_fw_ok, fw_parts};

fn with_keys(keys: &[(&str, &str)]) -> Params {
    let mut p = lv_params();
    for (k, v) in keys {
        p.set(k, v).expect("ключ");
    }
    p.validate().expect("проверка");
    p
}

fn levels_of(c: Cols, p: &Params, side: Side) -> Vec<Level> {
    build_levels_tracked(&sym(c), &p.sig.lv, side, true)
}

// ───────────────────────── lm: level price without averaging ─────────────────────────

#[test]
fn lm_level_price_is_the_extreme_pivot_in_the_breakout_direction() {
    // world `level_world`: maximum pivots 100.00 (bar 1) and 100.05 (bar 5); mean 100.025
    let off = levels_of(level_world(), &with_keys(&[]), Side::Long);
    assert_eq!(off[0].segs[0].1, px(100.025), "lm = 0: среднее, как раньше");
    let p = with_keys(&[("lm", "1")]);
    let on = levels_of(level_world(), &p, Side::Long);
    assert_eq!(on.len(), 1);
    assert_eq!(
        (on[0].born, on[0].end, on[0].first_bar),
        (off[0].born, off[0].end, off[0].first_bar),
        "состав и рождение те же"
    );
    assert_eq!(
        on[0].segs[0].1,
        px(100.0),
        "лонг: ближний — самый низкий из максимумов"
    );
    // each member has its own price
    assert_eq!(on[0].far_edge(0, 1), Some(px(100.0)));
    let mut m = on[0].mem[0].clone();
    m.sort_unstable();
    assert_eq!(
        m,
        vec![(HB as u32 + 1, px(100.0)), (HB as u32 + 5, px(100.05))]
    );
    // short (mirror around 200): minimum pivots 100.00 and 99.95; the price is the lowest minimum
    let mc = mirror(&level_world(), 200.0);
    let off = levels_of(mc.clone(), &with_keys(&[]), Side::Short);
    assert_eq!(off[0].segs[0].1, px(99.975));
    let on = levels_of(mc, &p, Side::Short);
    assert_eq!(
        on[0].segs[0].1,
        px(100.0),
        "шорт: ближний — самый высокий из минимумов"
    );
    assert_eq!(on[0].far_edge(0, -1), Some(-px(100.0)));
    // tolerance τ = 0.2 % is measured from the nearest pivot, not from the mean: pivots 100.00 and 100.30 — from the mean 100.15 by 0.15 % (there is a group), from the nearest 100.00 — 0.3 % (no group)
    let wide = || pivots_world(100.0, 100.30, None);
    assert_eq!(levels_of(wide(), &with_keys(&[]), Side::Long).len(), 1);
    assert!(levels_of(wide(), &p, Side::Long).is_empty());
    assert!(levels_of(mirror(&wide(), 200.0), &p, Side::Short).is_empty());
    // pivots 100.00 and 100.15: the second (100.15) pierced the nearest (100.00) beyond the tolerance (price tick 0.05) — the pierced pivot is discarded (TK-787, В-237), no pair
    let near = levels_of(pivots_world(100.0, 100.15, None), &p, Side::Long);
    assert!(near.is_empty(), "проколотый пивот в пару не входит");
    // cascade: 100.00 was pierced (100.10) — discarded; the third (100.05) with the second (100.10) — level {100.10; 100.05}, the price is the nearest, 100.05 (earlier version 100.10 → 100.05 with a pierced inner one)
    let cas = levels_of(pivots_world(100.0, 100.10, Some(100.05)), &p, Side::Long);
    assert_eq!(cas.len(), 1);
    assert_eq!(cas[0].segs[0].1, px(100.05));
    assert_eq!(cas[0].mem[0].len(), 2, "проколотый пивот не член");
}

// ───────────────────────── lz: zakol of two pivots ─────────────────────────

/// Bars `HB + i`: (maximum, close) — pivots `a` (bar 1), `b` (bar 4), optionally `c` (bar 6); the other bars are lower.
fn pivots_world(a: f64, b: f64, c: Option<f64>) -> Cols {
    let low = (98.0, 97.6);
    let top = |h: f64| (h, h - 0.4);
    let mut spec = vec![(99.0, 98.6), top(a), (98.5, 98.1), low, top(b), low];
    if let Some(c) = c {
        spec.extend([top(c), low]);
    }
    spec.extend([low, low]);
    bars_world(&spec)
}

#[test]
fn lz_second_pivot_beyond_the_first_cancels_a_two_pivot_level() {
    let p = with_keys(&[("lz", "1")]);
    let off = with_keys(&[]);
    // long: price tick of the world 0.05 (pierce tolerance — 1 price tick): the second maximum (100.10) is higher than the first (100.00) by more than the tolerance — «overshot»: no level; without the key — there is one
    assert_eq!(
        levels_of(pivots_world(100.0, 100.10, None), &off, Side::Long).len(),
        1
    );
    assert!(levels_of(pivots_world(100.0, 100.10, None), &p, Side::Long).is_empty());
    // higher by 1 price tick (100.05) — within the tolerance, the level is born
    assert_eq!(
        levels_of(pivots_world(100.0, 100.05, None), &p, Side::Long).len(),
        1
    );
    // the second is not higher than the first (99.95 and equal 100.00) — the level is born
    for second in [99.95, 100.0] {
        let lv = levels_of(pivots_world(100.0, second, None), &p, Side::Long);
        assert_eq!(lv.len(), 1, "второй пивот {second}");
    }
    // short: mirror — the second minimum below the first — cancellation, above — a level
    let mc = |a, b| mirror(&pivots_world(a, b, None), 200.0);
    assert!(levels_of(mc(100.0, 100.10), &p, Side::Short).is_empty());
    assert_eq!(levels_of(mc(100.0, 99.95), &p, Side::Short).len(), 1);
    assert_eq!(levels_of(mc(100.0, 100.10), &off, Side::Short).len(), 1);
}

#[test]
fn lz_cascade_of_three_pivots_is_not_cancelled() {
    // pivots 100.00, 100.10 (overshot) and 100.05: the pair {1, 2} is cancelled, the third pivot gives a cascade of three — the level is born on it
    let c = pivots_world(100.0, 100.10, Some(100.05));
    let off = levels_of(c.clone(), &with_keys(&[]), Side::Long);
    assert_eq!(
        off[0].born as usize,
        (HB + 6) * 60,
        "без lz — на втором пивоте"
    );
    // price versions: birth, joining of the third (then — the old pivot dropping out by the window L)
    assert_eq!(off[0].mem[1].len(), 3, "третий присоединился");
    assert_eq!(off[0].segs[1].0 as usize, (HB + 8) * 60);
    let on = levels_of(c, &with_keys(&[("lz", "1")]), Side::Long);
    assert_eq!(on.len(), 1);
    assert_eq!(on[0].born as usize, (HB + 8) * 60, "на третьем пивоте");
    assert_eq!(on[0].mem[0].len(), 3);
}

// ───────────────────────── fw: owner freshness ─────────────────────────

fn wcfg(fw: usize, k: usize, share: usize) -> SigCfg {
    let mut c = fcfg(0, k, share, 500);
    c.fw_min = fw;
    c
}

const SET: usize = 2000;

/// Closes `cl` in minutes `from..to`, the others — 100.0.
fn closes(from: usize, to: usize, cl: f64) -> Sym {
    fresh_cols(move |c| {
        for m in from..to {
            set(c, m, cl, cl, cl, cl);
        }
    })
}

#[test]
fn fw_entry_waits_the_minimum_after_the_level_is_set_and_needs_a_touch() {
    let lp = px(101.0);
    let s = closes(SET - 200, SET + 200, 100.7); // 0.297 % below the level — within the 0.5 % band
    let cfg = wcfg(30, 120, 50);
    let ok = |t: usize, touched: bool| fresh_fw_ok(&s, &cfg, (SET, SET), 1, lp, touched, t);
    assert!(!ok(SET + 29, true), "29 минут после постановки — рано");
    assert!(ok(SET + 30, true), "30 минут и проторговка — можно");
    assert!(!ok(SET + 30, false), "касания нет — нельзя");
    assert!(!ok(SET, true) && !ok(SET - 1, true));
}

#[test]
fn fw_consolidation_window_is_the_last_fk_minutes() {
    let lp = px(101.0);
    let cfg = wcfg(30, 120, 50);
    let t = SET + 130; // window [t − 120, t): share of 50 % of the minutes with data — 60 minutes in the band
    let in_band = |n: usize| closes(t - n, t, 100.7);
    assert!(fresh_fw_ok(&in_band(60), &cfg, (SET, SET), 1, lp, true, t));
    assert!(!fresh_fw_ok(&in_band(59), &cfg, (SET, SET), 1, lp, true, t));
    // a close at the level and beyond it in the window — refusal; before the window — does not interfere
    let beyond = |m: usize| {
        fresh_cols(move |c| {
            for x in t - 120..t {
                set(c, x, 100.7, 100.7, 100.7, 100.7);
            }
            set(c, m, 100.9, 101.2, 100.9, 101.0);
        })
    };
    assert!(!fresh_fw_ok(
        &beyond(t - 5),
        &cfg,
        (SET, SET),
        1,
        lp,
        true,
        t
    ));
    assert!(fresh_fw_ok(
        &beyond(t - 121),
        &cfg,
        (SET, SET),
        1,
        lp,
        true,
        t
    ));
    // minutes without data do not lower the share: of 40 minutes with data 20 in the band — 50 %
    let gaps = fresh_cols(|c| {
        for x in t - 120..t - 40 {
            set(c, x, 0.0, 0.0, 0.0, 0.0);
        }
        for x in t - 40..t - 20 {
            set(c, x, 100.7, 100.7, 100.7, 100.7);
        }
        for x in t - 20..t {
            set(c, x, 99.0, 99.0, 99.0, 99.0);
        }
    });
    assert!(fresh_fw_ok(&gaps, &cfg, (SET, SET), 1, lp, true, t));
    // short: frame with the opposite sign — level −99.0, closes 99.3 (in the frame below the level)
    let sh = fresh_cols(|c| {
        for x in SET - 100..SET + 100 {
            set(c, x, 99.3, 99.3, 99.3, 99.3);
        }
    });
    assert!(fresh_fw_ok(
        &sh,
        &cfg,
        (SET, SET),
        -1,
        px(-99.0),
        true,
        SET + 40
    ));
}

#[test]
fn fresh_of_set_follows_the_last_joined_pivot() {
    // pivots 100.00 (bar 1, active at 2), 100.05 (bar 4, active at 5): setting — confirmation of the second (new) pivot
    let lv = levels_of(
        pivots_world(100.0, 100.05, None),
        &with_keys(&[]),
        Side::Long,
    );
    assert_eq!(lv[0].fresh, vec![(HB as u32 + 6) * 60]);
    // third pivot (bar 6, active at 7): version 2 — setting on it
    let lv = levels_of(
        pivots_world(100.0, 100.05, Some(100.02)),
        &with_keys(&[]),
        Side::Long,
    );
    assert_eq!(lv[0].fresh[1], (HB as u32 + 8) * 60);
    assert_eq!(lv[0].fresh.len(), lv[0].segs.len());
}

/// World `level_world` (level 100.025 known since `BORN`, price tick 0.05): minutes `BORN + 10…` — close 99.8, high 99.8 (in the approach band, not a touch: the touch band starts at 99.975);
/// in minute `touch_at` — high 100.0 (touch: not below level − price tick), close 99.8.
fn approach_world(touch_at: Option<usize>) -> Cols {
    let mut c = level_world();
    for m in BORN + 10..BORN + 200 {
        set(&mut c, m, 99.8, 99.8, 99.8, 99.8);
    }
    if let Some(m) = touch_at {
        set(&mut c, m, 99.8, 100.0, 99.8, 99.8);
    }
    c
}

fn cand_minutes(c: Cols, p: &Params) -> Vec<usize> {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, Side::Long);
    let mut cs = Vec::new();
    candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
    cs.iter().map(|x| x.t as usize).collect()
}

#[test]
fn fw_candidates_start_after_the_wait_and_only_after_a_touch() {
    let off = cand_minutes(approach_world(Some(BORN + 12)), &with_keys(&[]));
    assert_eq!(
        off.first(),
        Some(&(BORN + 10)),
        "без fw — с первой минуты в зоне"
    );
    let fw = with_keys(&[("fw", "30"), ("fm", "50"), ("fk", "60")]);
    let on = cand_minutes(approach_world(Some(BORN + 12)), &fw);
    // setting = birth (BORN); window [t − 60, t): minutes from BORN + 10 in the band, share 50 % — 30 minutes in the band: t = BORN + 40; touch — at BORN + 12 (in the last 60 minutes)
    assert_eq!(
        on.first(),
        Some(&(BORN + 40)),
        "30 минут проторговки в окне и 30 минут после постановки"
    );
    assert!(on.iter().all(|t| off.contains(t)), "подмножество прежних");
    // no touch — no candidates at all; a later touch — candidates only after it
    assert!(cand_minutes(approach_world(None), &fw).is_empty());
    // a touch older than fk minutes gives no tolerance: after BORN + 72 there are no candidates
    assert!(on.iter().all(|&t| t <= BORN + 72), "{on:?}");
    let late = cand_minutes(approach_world(Some(BORN + 60)), &fw);
    assert_eq!(
        late.first(),
        Some(&(BORN + 61)),
        "касание в минуте 60 учитывается со следующей"
    );
}

#[test]
fn fw_touch_counts_only_after_the_level_is_set_not_the_pivot_extremum_before_it() {
    // level of the world `level_world` set at BORN; the extremum of the 2nd pivot (100.05 — in the touch band 99.975…) — 120 minutes earlier, in the first minute of bar HB + 5
    let fw = with_keys(&[("fw", "30"), ("fm", "50"), ("fk", "180")]);
    // fk = 180 > lag 120: the touch window `[t − fk, t)` without the lower bound `set` would capture the pivot extremum — there is no touch after setting, there must be no candidates
    assert!(
        cand_minutes(approach_world(None), &fw).is_empty(),
        "экстремум нового пивота до постановки — не касание"
    );
    // a real touch after setting (BORN + 12) — candidates appear, and all are no earlier than it
    let on = cand_minutes(approach_world(Some(BORN + 12)), &fw);
    assert!(!on.is_empty(), "касание после постановки допускает вход");
    assert!(on.iter().all(|&t| t >= BORN + 30), "{on:?}");
}

// ───────────────────────── fx: maximum minutes from the pivot to the entry (TK-768) ─────────────────────────

#[test]
fn fx_rejects_entries_after_the_window_and_admits_inside_it() {
    let lp = px(101.0);
    let s = closes(SET - 200, SET + 600, 100.7);
    let mut cfg = wcfg(30, 120, 50);
    cfg.fx_min = 300;
    let ok = |cfg: &SigCfg, t: usize| fresh_fw_ok(&s, cfg, (SET, SET), 1, lp, true, t);
    assert!(!ok(&cfg, SET + 29), "fw — минимум: раньше нельзя");
    assert!(ok(&cfg, SET + 30) && ok(&cfg, SET + 299), "внутри окна");
    assert!(ok(&cfg, SET + 300), "ровно fx минут от пивота — ещё можно");
    assert!(
        !ok(&cfg, SET + 301) && !ok(&cfg, SET + 500),
        "позже fx — нельзя"
    );
    cfg.fx_min = 0;
    assert!(
        ok(&cfg, SET + 301) && ok(&cfg, SET + 500),
        "fx = 0: правило выключено, допуск прежний"
    );
    // fx = fw: a window of one minute
    cfg.fx_min = 30;
    assert!(ok(&cfg, SET + 30) && !ok(&cfg, SET + 31));
}

#[test]
fn fx_candidates_stop_after_the_window_counted_from_the_pivot_extremum() {
    // TK-787. A world with three pivots: maximum of the 2nd — minute `S0 − 120`, its confirmation (setting of version 1) — `S0`; maximum of the 3rd — minute `S0`,
    // its confirmation (setting of version 2) — `S0 + 120`. The window is counted from the pivot extremum, not from the confirmation.
    let s0 = (HB + 6) * 60;
    let world = || {
        let mut c = pivots_world(100.0, 100.05, Some(100.02));
        // the rest — in the entry zone (99.8)
        for m in (s0 + 1..s0 + 60).chain(s0 + 120..s0 + 700) {
            set(&mut c, m, 99.8, 99.8, 99.8, 99.8);
        }
        c
    };
    let keys = [("fw", "30"), ("fm", "0"), ("ft", "0"), ("fc", "0")];
    let off = cand_minutes(world(), &with_keys(&keys));
    assert!(
        off.iter().all(|&t| t >= s0),
        "вход раньше подтверждения невозможен: {off:?}"
    );
    assert!(
        off.contains(&(s0 + 250)) && off.contains(&(s0 + 400)),
        "fx = 0: допуск до конца жизни уровня"
    );
    // fx = 200: version 2 (extremum `S0`) is admitted up to `S0 + 200`; from the confirmation (`S0 + 120`) the window would run up to `S0 + 320`
    let on = cand_minutes(
        world(),
        &with_keys(&[keys.as_slice(), &[("fx", "200")]].concat()),
    );
    let expected: Vec<usize> = off.iter().copied().filter(|&t| t <= s0 + 200).collect();
    assert_eq!(on, expected, "окно версии 2 — до экстремум + fx");
    assert!(on.contains(&(s0 + 200)) && !on.contains(&(s0 + 201)));
    assert!(off.contains(&(s0 + 250)) && !on.contains(&(s0 + 250)));
    // fx = 45: the pivot is confirmed later than `fx` minutes after its extremum (120 minutes) — the level is never admitted (counting from the confirmation there would be admission)
    let tight = cand_minutes(
        world(),
        &with_keys(&[keys.as_slice(), &[("fx", "45")]].concat()),
    );
    assert!(tight.is_empty(), "{tight:?}");
}

#[test]
fn ext_follows_the_last_joined_pivot_extremum() {
    // pivots 100.00 (bar 1), 100.05 (bar 4): setting — confirmation of the 2nd, extremum — first minute of bar 4; the third (bar 6) — version 2
    let hb = HB as u32;
    let lv = levels_of(
        pivots_world(100.0, 100.05, Some(100.02)),
        &with_keys(&[]),
        Side::Long,
    );
    // third version — recomputation without a new pivot (setting and extremum the same as in the second)
    assert_eq!(
        lv[0].fresh,
        vec![(hb + 6) * 60, (hb + 8) * 60, (hb + 8) * 60]
    );
    assert_eq!(lv[0].ext, vec![(hb + 4) * 60, (hb + 6) * 60, (hb + 6) * 60]);
    assert_eq!(lv[0].ext.len(), lv[0].segs.len());
    assert_eq!(lv[0].ext_at(0), ((hb + 4) * 60) as usize);
    assert_eq!(lv[0].ext_at(1), ((hb + 6) * 60) as usize);
    // short: the same minutes
    let sh = levels_of(
        mirror(&pivots_world(100.0, 100.05, Some(100.02)), 200.0),
        &with_keys(&[]),
        Side::Short,
    );
    assert_eq!(sh[0].ext, lv[0].ext);
}

#[test]
fn window_counts_from_the_pivot_extremum_not_from_the_confirmation() {
    // TK-787 (owner 30.11: «последний пивот был 07.11 23:13, а сделка 08.11 06:36»): extremum 167 minutes before the confirmation, `fx = 400`
    let lp = px(101.0);
    let s = closes(SET - 200, SET + 700, 100.7);
    let ext = SET - 167;
    let mut cfg = wcfg(15, 120, 50);
    cfg.fx_min = 400;
    let ok = |t: usize| fresh_fw_ok(&s, &cfg, (SET, ext), 1, lp, true, t);
    // confirmation + 276 = extremum + 443: counted from the confirmation it would be admitted (276 ≤ 400), from the pivot — refusal
    assert!(!ok(SET + 276), "443 минуты от пивота — вне окна");
    assert!(fresh_fw_ok(&s, &cfg, (SET, SET), 1, lp, true, SET + 276));
    assert!(
        ok(ext + 400) && !ok(ext + 401),
        "граница — fx минут от пивота"
    );
    // fw — from the extremum: the extremum 5 minutes before the confirmation, 10 more minutes must be waited after the confirmation
    cfg.fx_min = 0;
    let near = SET - 5;
    let ok_near = |t: usize| fresh_fw_ok(&s, &cfg, (SET, near), 1, lp, true, t);
    assert!(!ok_near(near + 14) && ok_near(near + 15));
    // before the confirmation there is no entry, even if the window from the extremum has already passed (no look-ahead)
    let old = SET - 300;
    let ok_old = |t: usize| fresh_fw_ok(&s, &cfg, (SET, old), 1, lp, true, t);
    assert!(!ok_old(SET - 1) && ok_old(SET));
    // the independent part of the tolerance `fw_parts` (window) matches the conditions of `fresh_fw_ok`
    cfg.fx_min = 400;
    for t in [SET - 1, SET, SET + 232, SET + 233, SET + 234, SET + 276] {
        let w = fw_parts(&s, &cfg, (SET, ext), 1, lp, true, t)[0];
        assert_eq!(w, t >= SET && t >= ext + 15 && t <= ext + 400, "t = {t}");
    }
}

#[test]
fn fx_key_validates_parses_and_enters_the_cache_key_only_when_on() {
    let bad = |line: &str| parse_variant(line).is_err();
    assert!(bad("x fx=300"), "fx требует fw > 0");
    assert!(bad("x fw=30 fx=20"), "fx ≥ fw");
    assert!(!bad("x fw=30 fx=300") && !bad("x fw=30 fx=30") && !bad("x fw=30 fx=0"));
    let (_, p) = parse_variant("x fw=30 fx=300").expect("разбор");
    assert_eq!((p.sig.fw_min, p.sig.fx_min), (30, 300));
    let base = Params::base().sig;
    assert!(!cfg_key_text(&base).contains("fx_min"));
    assert!(!sig_text(&base).contains("fx_min"));
    assert!(cfg_key_text(&p.sig).contains("fx_min=300"));
    assert!(sig_text(&p.sig).contains("fx_min"));
}

#[test]
fn owner_keys_validate_parse_and_enter_the_cache_key_only_when_on() {
    let bad = |line: &str| parse_variant(line).is_err();
    assert!(bad("x lm=2") && bad("x lz=1 n_bounce=3") && bad("x lm=1 lx=1"));
    assert!(!bad("x fw=30"), "fw без fm допустим: доли проторговки нет");
    assert!(bad("x fw=30 fh=4"), "fw при включённом (а), без fm");
    assert!(bad("x ft=3") && bad("x fw=30 fc=3"), "ft, fc: 0, 1 или 2");
    assert!(bad("x ft=2") && bad("x fc=0"), "ft, fc — части fw");
    assert!(!bad("x fw=30 fm=0 ft=0 fc=0") && !bad("x fw=30 ft=2 fc=2"));
    assert!(bad("x lr=1") && !bad("x lm=1 lr=1"), "lr требует lm = 1");
    assert!(
        bad("x bt=1") && !bad("x lm=1 bt=1") && !bad("x pp=1 bt=1"),
        "bt: нужен lm, lz, pp или fw"
    );
    assert!(bad("x fw=30 fm=50 fh=4"), "fw при включённом (а)");
    assert!(bad("x fw=200 fm=50 fk=120"), "fw > fk");
    assert!(bad("x fz=4"), "fz упразднён (В-197)");
    assert!(bad("x pp=1 pk=1"), "pp заменяет pk");
    assert!(bad("x li=1"), "li требует lm = 1");
    assert!(bad("x lm=1 pk=1"), "lm = 1 несовместим с pk");
    let (_, p) = parse_variant("x lm=1 lz=1 pp=1 fw=30 fm=50").expect("разбор");
    assert_eq!(
        (p.sig.lv.lm, p.sig.lv.lz, p.sig.lv.pp, p.sig.fw_min),
        (1, true, true, 30)
    );
    // off — the key text and the fingerprint as before
    let base = Params::base().sig;
    let t0 = cfg_key_text(&base);
    assert!(
        !t0.contains("lm=")
            && !t0.contains("fw_min")
            && !t0.contains("lz=")
            && !t0.contains("pp=")
            && !t0.contains("lr=")
            && !t0.contains("bt=")
            && !t0.contains("ft=")
            && !t0.contains("fc=")
    );
    let dbg = fingerprint(&Params::base());
    assert!(
        !dbg.contains("lm:")
            && !dbg.contains("lz:")
            && !dbg.contains("fw_min")
            && !dbg.contains("pp:")
            && !dbg.contains(" lr:")
            && !dbg.contains(" bt:")
            && !dbg.contains(" ft:")
            && !dbg.contains(" fc:")
    );
    let with = |f: &dyn Fn(&mut SigCfg)| {
        let mut c = base.clone();
        f(&mut c);
        cfg_key_text(&c)
    };
    let keys = [
        t0,
        with(&|c| c.lv.lm = 1),
        with(&|c| c.lv.lz = true),
        with(&|c| (c.lv.lm, c.lv.lz) = (1, true)),
        with(&|c| c.lv.pp = true),
        with(&|c| c.lv.li = true),
        with(&|c| (c.lv.lm, c.lv.li) = (1, true)),
        with(&|c| c.fw_min = 30),
        with(&|c| c.fw_min = 31),
        with(&|c| (c.lv.lm, c.lv.lr) = (1, true)),
        with(&|c| (c.lv.lm, c.lv.bt) = (1, true)),
        with(&|c| (c.fw_min, c.ft) = (30, 0)),
        with(&|c| (c.fw_min, c.ft) = (30, 2)),
        with(&|c| (c.fw_min, c.fc) = (30, 0)),
        with(&|c| (c.fw_min, c.fc) = (30, 2)),
    ];
    let distinct: std::collections::HashSet<&String> = keys.iter().collect();
    assert_eq!(distinct.len(), keys.len(), "{keys:?}");
}

// ───────────────────────── ft, fc, fm = 0: parts of the rule fw as separate switches (К1) ─────────────────────────

/// `approach_world` with a touch `hi` (close 99.8) in minute `BORN + 12`: 99.9 — in the τ band (0.2 % of 100.025 — from 99.825), but not in the «price tick» band (from 99.975).
fn tau_touch_world(hi: f64) -> Cols {
    let mut c = approach_world(None);
    set(&mut c, BORN + 12, 99.8, hi, 99.8, 99.8);
    c
}

#[test]
fn ft_touch_switch_none_tick_band_or_tau_band() {
    let own = |ft: &'static str| {
        with_keys(&[
            ("fw", "30"),
            ("fm", "0"),
            ("fc", "0"),
            ("fk", "60"),
            ("ft", ft),
        ])
    };
    // ft = 1 (as before): there is no touch in the «price tick» band — no candidates at all
    assert!(cand_minutes(approach_world(None), &own("1")).is_empty());
    assert!(cand_minutes(tau_touch_world(99.9), &own("1")).is_empty());
    // ft = 0: no separate touch — entry `fw` minutes after the pivot extremum (TK-787; the extremum of the 2nd pivot — 20 minutes before the setting `BORN`), then without restriction
    let none = cand_minutes(approach_world(None), &own("0"));
    assert_eq!(none.first(), Some(&(BORN + 10)));
    assert!(none.iter().any(|&t| t > BORN + 72), "{none:?}");
    // ft = 2: τ band, a touch in any minute after setting (not only in the last fk)
    assert!(cand_minutes(approach_world(None), &own("2")).is_empty());
    let tau = cand_minutes(tau_touch_world(99.9), &own("2"));
    assert_eq!(
        tau.first(),
        Some(&(BORN + 13)),
        "первая минута после касания (окно от экстремума уже открыто)"
    );
    assert!(
        tau.iter().any(|&t| t > BORN + 72),
        "касание старше fk допуск не отнимает: {tau:?}"
    );
    // a touch in the τ band at minute 12 — not earlier than it: candidates only after the touch and the waiting
    assert!(tau.iter().all(|&t| t > BORN + 12));
}

#[test]
fn fc_close_rule_off_beyond_tolerance_or_at_the_level() {
    let lp = px(101.0);
    let t = SET + 130;
    // closes in the window — at the level (101.00), within the pierce tolerance (101.01; price tick of the world 0.01 ≤ 0.05 %), beyond the tolerance (101.03); fm = 0 — no share
    let world = |cl: f64| closes(t - 120, t, cl);
    let ok = |cl: f64, fc: u8, share: usize| {
        let mut cfg = wcfg(30, 120, share);
        cfg.fc = fc;
        fresh_fw_ok(&world(cl), &cfg, (SET, SET), 1, lp, true, t)
    };
    assert!(!ok(101.0, 1, 0), "fc = 1: закрытие на уровне — отказ");
    assert!(!ok(101.01, 1, 0) && !ok(101.03, 1, 0));
    assert!(ok(101.0, 2, 0), "fc = 2: на уровне допустимо");
    assert!(ok(101.01, 2, 0), "fc = 2: в допуске прокола допустимо");
    assert!(!ok(101.03, 2, 0), "fc = 2: за допуском — отказ");
    assert!(ok(101.0, 0, 0) && ok(101.03, 0, 0), "fc = 0: правила нет");
    // fm = 0: no consolidation share — far closes (90) do not interfere; fm = 50 — the share is needed
    assert!(ok(90.0, 1, 0), "fm = 0: без доли");
    assert!(!ok(90.0, 1, 50), "fm = 50: закрытий в полосе нет");
    // fm is set, fc = 0: the share is computed, a close at the level neither adds to the share nor is forbidden
    assert!(!ok(90.0, 0, 50));
}

// ───────────────────────── lr: unpierced members return to the free ones after the pierce of the main one (К2) ─────────────────────────

#[test]
fn lr_pierced_main_returns_the_unpierced_members_to_free_pivots() {
    let low = (98.0, 97.6);
    let top = |h: f64| (h, h - 0.4);
    // A = 100.15 (bar 1), B = 100.00 (bar 4): the main one is the nearest, B; bar 8 (maximum 100.10) pierces B beyond the tolerance 0.05, A (100.15) is untouched; bar 8 is itself a new pivot
    let spec = [
        (99.0, 98.6),
        top(100.15),
        (98.5, 98.1),
        low,
        top(100.0),
        low,
        low,
        low,
        (100.10, 99.7),
        low,
        low,
        low,
    ];
    let lv = |lr: &'static str| {
        levels_of(
            bars_world(&spec),
            &with_keys(&[("lm", "1"), ("li", "1"), ("lr", lr)]),
            Side::Long,
        )
    };
    let off = lv("0");
    assert_eq!(off.len(), 1, "без lr отменённый сетап уносит A");
    assert_eq!((off[0].end as usize, off[0].why), ((HB + 9) * 60, 2));
    let on = lv("1");
    assert_eq!(
        on.len(),
        2,
        "с lr A возвращается и входит в сетап с новым пивотом"
    );
    assert_eq!(
        (on[0].end, on[0].why),
        (off[0].end, 2),
        "первый сетап прежний"
    );
    assert_eq!(on[1].segs[0].1, px(100.10), "ближний — новый пивот");
    let mut m = on[1].mem[0].clone();
    m.sort_unstable();
    assert_eq!(
        m,
        vec![(HB as u32 + 1, px(100.15)), (HB as u32 + 8, px(100.10))]
    );
}

// ───────────────────────── pp: any minute pierce, tolerance 1 price tick ≤ 0.05 % ─────────────────────────

#[test]
fn tick_is_the_gcd_of_prices_and_the_tolerance_is_one_tick_up_to_five_bp() {
    use crate::breakout::levels::pierce_tol;
    // prices of the world `level_world` are multiples of 0.05
    assert_eq!(sym(level_world()).tick(), px(0.05));
    // tolerance: price tick ≤ 0.05 % of the price — one price tick, otherwise 0
    assert_eq!(pierce_tol(px(0.05), px(100.0)), px(0.05));
    assert_eq!(
        pierce_tol(px(0.06), px(100.0)),
        0,
        "шаг 0,06 % — допуска нет"
    );
    assert_eq!(pierce_tol(px(0.01), px(100.0)), px(0.01));
    assert_eq!(pierce_tol(0, px(100.0)), 0, "шаг неизвестен — допуска нет");
}

#[test]
fn pp_any_minute_pierce_beyond_one_tick_kills_the_level_for_the_next_minutes() {
    let p = with_keys(&[("lm", "1"), ("pp", "1"), ("ban", "0")]);
    // level 100.00 (nearest pivot), price tick 0.05 (0.05 % of the price — tolerance 1 price tick): high 100.05 — within the tolerance, high 100.10 — a pierce
    let spike = |hi: f64| {
        let mut c = approach_world(None);
        set(&mut c, BORN + 50, 99.8, hi, 99.8, 99.8);
        c
    };
    let within = cand_minutes(spike(100.05), &p);
    assert!(
        within.contains(&(BORN + 51)),
        "заход на 1 шаг уровень не убивает"
    );
    let pierced = cand_minutes(spike(100.10), &p);
    assert!(
        pierced.iter().all(|&t| t <= BORN + 50),
        "заход на 2 шага убивает со следующей минуты: {pierced:?}"
    );
    assert!(pierced.contains(&(BORN + 49)));
}

// ───────────────────────── li: setup integrity instead of pivot aging ─────────────────────────

#[test]
fn li_chain_rule_ends_the_setup_at_the_last_confirmation_plus_l_days() {
    // l = 1 day: with `li` the setup is cancelled at «setting + 1440», without `li` — when the oldest pivot drops out by the window from its bar
    let lv = |keys: &[(&str, &str)]| {
        let mut k = vec![("l_days", "1"), ("lm", "1")];
        k.extend_from_slice(keys);
        levels_of(level_world(), &with_keys(&k), Side::Long)
    };
    let li = lv(&[("li", "1")]);
    assert_eq!((li[0].end as usize, li[0].why), (BORN + 1440, 1));
    let old = lv(&[]);
    assert!((old[0].end as usize) < BORN + 1440 && old[0].why == 1);
}

#[test]
fn lm_main_level_pierced_after_the_setup_ends_it_at_the_hour_close() {
    // pierce of the main one (100.00; tolerance 0.05) by minute BORN + 100 (high 100.20): no level from the close of hour BORN + 120
    let mut c = level_world();
    set(&mut c, BORN + 100, 90.0, 100.2, 90.0, 90.0);
    let lv = levels_of(c, &with_keys(&[("lm", "1"), ("li", "1")]), Side::Long);
    assert_eq!((lv[0].end as usize, lv[0].why), (BORN + 120, 2));
}

#[test]
fn pivot_minutes_give_extremum_and_confirmation_minutes_for_the_setup_print() {
    use crate::breakout::levels::pivot_minutes;
    let p = with_keys(&[]);
    let s = sym(level_world());
    let hb = HB as u32;
    let m = pivot_minutes(&s, &p.sig.lv, Side::Long);
    // pivots of bars 1 and 5: extremum — first minute of the bar; confirmation — close of bar `max(h + k, бар глубины)` (both — bar h + 1)
    assert_eq!(m.len(), 2);
    assert_eq!(
        m[&(hb + 1, px(100.0))],
        ((hb + 1) * 60, (hb + 3) * 60),
        "пивот бара 1"
    );
    assert_eq!(
        m[&(hb + 5, px(100.05))],
        ((hb + 5) * 60, (hb + 7) * 60),
        "подтверждение второго пивота = рождение уровня"
    );
    // short: mirror — the same minutes
    let sm = sym(mirror(&level_world(), 200.0));
    let ms = pivot_minutes(&sm, &p.sig.lv, Side::Short);
    assert_eq!(ms[&(hb + 1, px(100.0))].1, (hb + 3) * 60);
}

// ───────────────────────── bt (TK-751): exchange price tick (Binance USD-M) by minute instead of the GCD of the minute bar prices ─────────────────────────

/// A coin of the world with the exchange price tick by intervals `(первая минута, шаг)`.
fn sym_ex(c: Cols, ticks: &[(usize, f64)]) -> Sym {
    let mut s = sym(c);
    s.set_ex_ticks(ticks.iter().map(|&(m, t)| (m as u32, px(t))).collect());
    s
}

fn levels_ex(c: Cols, keys: &[(&str, &str)], ticks: &[(usize, f64)]) -> Vec<Level> {
    let p = with_keys(keys);
    build_levels_tracked(&sym_ex(c, ticks), &p.sig.lv, Side::Long, true)
}

#[test]
fn bt_tick_at_follows_the_interval_in_force_and_falls_back_to_the_price_gcd() {
    let s = sym_ex(level_world(), &[(0, 0.01), (1000, 0.05), (2000, 0.1)]);
    let at = |m: usize| s.tick_at(m, true);
    assert_eq!((at(0), at(999)), (px(0.01), px(0.01)));
    assert_eq!((at(1000), at(1999)), (px(0.05), px(0.05)));
    assert_eq!((at(2000), at(1_000_000)), (px(0.1), px(0.1)));
    assert_eq!(s.tick_at(1500, false), px(0.05), "без bt — НОД цен мира");
    assert_eq!(
        s.tick_min(900, 1100, true),
        px(0.01),
        "бар через смену — наименьший шаг"
    );
    assert_eq!(s.tick_min(1000, 1500, true), px(0.05));
    assert_eq!(s.tick_min(1999, 2001, true), px(0.05));
    assert_eq!(s.tick_min(0, 5000, true), px(0.01));
    // the coin is not in the exchange file — the former price tick
    let g = sym(level_world());
    assert!(!g.has_ex_ticks());
    assert_eq!(
        (g.tick_at(5, true), g.tick_min(0, 10, true)),
        (px(0.05), px(0.05))
    );
}

#[test]
fn bt_file_gives_intervals_by_grid_minute_and_rejects_bad_rows() {
    use crate::breakout::data::{parse_ex_ticks, t0_ms};
    let t0 = t0_ms();
    let text = format!(
        "symbol,from_ms,tick_e8\nAAAUSDT,0,1000\nAAAUSDT,{},10000\nBBBUSDT,0,500000\n",
        t0 + 90 * 60_000 + 59_999
    );
    let m = parse_ex_ticks(&text).expect("разбор");
    assert_eq!(m["AAAUSDT"], vec![(0, 1000), (90, 10000)], "минута — вниз");
    assert_eq!(m["BBBUSDT"], vec![(0, 500_000)]);
    assert!(
        parse_ex_ticks("symbol,from_ms,tick_e8\nA,0,0\n").is_err(),
        "шаг ≤ 0"
    );
    assert!(
        parse_ex_ticks("symbol,from_ms,tick_e8\nA,0\n").is_err(),
        "нет колонки"
    );
    assert!(
        parse_ex_ticks(&format!("h\nA,{},5\nA,0,6\n", t0 + 600_000)).is_err(),
        "не по возрастанию"
    );
}

#[test]
fn bt_coarser_and_finer_exchange_tick_change_the_zakol_tolerance() {
    let lz = [("lz", "1")];
    let bt = [("lz", "1"), ("bt", "1")];
    // pivots 100.00 and 100.05; GCD of the world prices 0.05 (0.05 % of the price) ⇒ tolerance 0.05 — the level is born
    let w = || pivots_world(100.0, 100.05, None);
    assert_eq!(levels_of(w(), &with_keys(&lz), Side::Long).len(), 1);
    // the exchange is finer (0.01) ⇒ tolerance 0.01 — the second is higher than the first by 0.05, zakol, no level
    assert!(
        levels_ex(w(), &bt, &[(0, 0.01)]).is_empty(),
        "мельче: допуск 0,01"
    );
    // the exchange is coarser (0.1 = 0.1 % of the price > 0.05 %) ⇒ tolerance 0 — zakol here too
    assert!(
        levels_ex(w(), &bt, &[(0, 0.1)]).is_empty(),
        "грубее: допуска нет"
    );
    // prices 100.00 and 100.03 give GCD 0.01 (tolerance 0.01 — zakol); the exchange is coarser (0.05) ⇒ tolerance 0.05 — the level is born
    let w3 = || pivots_world(100.0, 100.03, None);
    assert!(levels_of(w3(), &with_keys(&lz), Side::Long).is_empty());
    assert_eq!(levels_ex(w3(), &bt, &[(0, 0.05)]).len(), 1, "грубее НОД");
    // the coin is not in the file — as without bt
    assert!(levels_ex(w3(), &bt, &[]).is_empty());
}

#[test]
fn bt_exchange_tick_changing_between_the_pivots_applies_the_step_at_the_confirmation_minute() {
    let bt = [("lz", "1"), ("bt", "1")];
    let w = || pivots_world(100.0, 100.05, None);
    let born = levels_of(w(), &with_keys(&[]), Side::Long)[0].born as usize;
    // price tick 0.01 until the confirmation minute of the second pivot, 0.05 from the next one: tolerance 0.01 ⇒ zakol
    assert!(levels_ex(w(), &bt, &[(0, 0.01), (born, 0.05)]).is_empty());
    // the new price tick is in effect already on the last minute of the confirmation bar ⇒ tolerance 0.05, the level is born
    assert_eq!(levels_ex(w(), &bt, &[(0, 0.01), (born - 1, 0.05)]).len(), 1);
    // reverse change: 0.05 before the confirmation and 0.01 after — at the confirmation the old price tick is in effect ⇒ it is born
    assert_eq!(levels_ex(w(), &bt, &[(0, 0.05), (born, 0.01)]).len(), 1);
}

/// World «main one lower»: pivots 100.05 and 100.00 (the main one for `lm = 1` — 100.00), prices are multiples of 0.05; price tick 0.05 gives tolerance 0.05 (0.05 % of the price — an attempt up to 100.05 inclusive is not a pierce).
/// Minute `spike` — high 100.05: a pierce at a price tick finer than 0.05.
fn spike_world(spike: Option<usize>) -> Cols {
    let mut c = pivots_world(100.05, 100.0, None);
    if let Some(m) = spike {
        set(&mut c, m, 98.0, 100.05, 98.0, 98.0);
    }
    c
}

fn born_of_spike_world() -> usize {
    levels_of(spike_world(None), &with_keys(&[("lm", "1")]), Side::Long)[0].born as usize
}

#[test]
fn bt_pierce_of_the_main_level_uses_the_step_of_the_pierce_minute() {
    let (born, m) = (born_of_spike_world(), born_of_spike_world() + 30);
    let bt = [("lm", "1"), ("bt", "1")];
    let off = levels_of(spike_world(Some(m)), &with_keys(&[("lm", "1")]), Side::Long);
    assert_ne!(off[0].why, 2, "без bt заход на 0,05 в допуске 0,05");
    // exchange price tick 0.01: an attempt to 0.05 — a pierce of the main one, no level from the close of the hour of the attempt minute
    let fine = levels_ex(spike_world(Some(m)), &bt, &[(0, 0.01)]);
    assert_eq!((fine[0].end as usize, fine[0].why), (born + 60, 2));
    // exchange price tick 0.05 — as the GCD: not a pierce
    assert_ne!(levels_ex(spike_world(Some(m)), &bt, &[(0, 0.05)])[0].why, 2);
    // the price tick changes inside the hourly pierce bar: at the attempt minute itself it is already 0.05 ⇒ no pierce; from the next minute — a pierce at the old price tick
    let up_at = levels_ex(spike_world(Some(m)), &bt, &[(0, 0.01), (m, 0.05)]);
    assert_ne!(up_at[0].why, 2, "на минуте захода действует новый шаг 0,05");
    let up_after = levels_ex(spike_world(Some(m)), &bt, &[(0, 0.01), (m + 1, 0.05)]);
    assert_eq!((up_after[0].end as usize, up_after[0].why), (born + 60, 2));
    // price tick finer before the change and coarser after — a pierce only where the price tick is fine at the attempt minute; price tick 0.05 → 0.01 at the attempt minute — a pierce
    let down_at = levels_ex(spike_world(Some(m)), &bt, &[(0, 0.05), (m, 0.01)]);
    assert_eq!((down_at[0].end as usize, down_at[0].why), (born + 60, 2));
}

#[test]
fn bt_pp_minute_kill_uses_the_step_of_that_minute() {
    let born = born_of_spike_world();
    let m = born + 50;
    let cands = |ticks: &[(usize, f64)]| {
        let mut c = spike_world(Some(m));
        for x in born + 10..born + 200 {
            if x != m {
                set(&mut c, x, 99.8, 99.8, 99.8, 99.8);
            }
        }
        let p = with_keys(&[("lm", "1"), ("pp", "1"), ("bt", "1"), ("ban", "0")]);
        let s = sym_ex(c, ticks);
        let lv = build_levels(&s, &p.sig.lv, Side::Long);
        let mut cs = Vec::new();
        candidates(&s, &lv, &p.sig, Side::Long, &mut cs);
        cs.iter().map(|x| x.t as usize).collect::<Vec<_>>()
    };
    // price tick 0.05 (as the GCD of the world): high 100.00 within the tolerance — the level is alive after the attempt minute
    assert!(cands(&[(0, 0.05)]).contains(&(m + 1)));
    // price tick 0.01: an attempt to 0.05 — a pierce, no candidates after the minute
    let fine = cands(&[(0, 0.01)]);
    assert!(
        fine.contains(&(m - 1)) && fine.iter().all(|&t| t <= m),
        "{fine:?}"
    );
    // change to 0.05 exactly at the attempt minute — no pierce; from the next — a pierce at the old price tick
    assert!(cands(&[(0, 0.01), (m, 0.05)]).contains(&(m + 1)));
    assert!(cands(&[(0, 0.01), (m + 1, 0.05)]).iter().all(|&t| t <= m));
}

#[test]
fn bt_close_beyond_tolerance_rule_uses_the_step_of_the_checked_minute() {
    let lp = px(101.0);
    let t = SET + 130;
    let ok = |cl: f64, ticks: &[(usize, f64)]| {
        let mut s = closes(t - 120, t, cl);
        s.set_ex_ticks(ticks.iter().map(|&(m, x)| (m as u32, px(x))).collect());
        let mut cfg = wcfg(30, 120, 0);
        cfg.fc = 2;
        cfg.lv.bt = true;
        fresh_fw_ok(&s, &cfg, (SET, SET), 1, lp, true, t)
    };
    // closes 101.03: price tick 0.01 ⇒ tolerance up to 101.01 — refusal; price tick 0.05 ⇒ tolerance up to 101.05 — allowed
    assert!(!ok(101.03, &[(0, 0.01)]));
    assert!(ok(101.03, &[(0, 0.05)]));
    // price tick 0.05 only from the middle of the window: the window minutes before the change (price tick 0.01) refuse
    assert!(!ok(101.03, &[(0, 0.01), (t - 60, 0.05)]));
    assert!(ok(101.03, &[(0, 0.01), (t - 121, 0.05)]));
}

// ───────────────────────── TK-749: level funnel ─────────────────────────

#[test]
fn funnel_counts_levels_and_leaves_candidates_unchanged() {
    use crate::breakout::funnel::{self, FunLocal};
    use crate::breakout::levels::build_levels_funnel;
    use crate::breakout::tick::FunSink;
    let fw = with_keys(&[("fw", "30"), ("fm", "50"), ("fk", "60")]);
    let run = |c: Cols, fun: Option<&mut FunLocal>| {
        let s = sym(c);
        let lv = build_levels(&s, &fw.sig.lv, Side::Long);
        let (mut outs, mut fg) = (vec![Vec::new()], [[0u64; 4]]);
        candidates_group(
            &s,
            &lv,
            &[&fw.sig],
            Side::Long,
            &mut outs,
            &mut fg,
            CandOpts {
                trace: None,
                fun: fun.map_or(FunSink::Off, FunSink::Own),
                diag: None,
                watch: None,
            },
        );
        outs.remove(0)
            .iter()
            .map(|x| (x.t, x.level, x.lp))
            .collect::<Vec<_>>()
    };
    // with a touch: the candidates are the same with the funnel and without; the level passed all the rules (r_cons), the level row — one
    let plain = run(approach_world(Some(BORN + 12)), None);
    let mut f = FunLocal::new(0, usize::MAX);
    assert_eq!(run(approach_world(Some(BORN + 12)), Some(&mut f)), plain);
    assert!(!plain.is_empty());
    let n = |f: &FunLocal, i: usize| f.n[i];
    assert_eq!((n(&f, funnel::ALIVE), n(&f, funnel::NOAPP_NONE)), (1, 0));
    assert_eq!(n(&f, funnel::REACH + 7), 1, "дошёл до кандидата");
    assert_eq!(f.rows.len(), 1);
    // without a touch: the waiting is passed, the touch is not; no candidates, the level is cut by the touch
    let mut g = FunLocal::new(0, usize::MAX);
    assert!(run(approach_world(None), Some(&mut g)).is_empty());
    assert_eq!(n(&g, funnel::REACH + 5), 1, "ожидание пройдено");
    assert_eq!(n(&g, funnel::REACH + 6), 0, "касания нет");
    // formation: world `level_world` — two pivots, the first does not form a group, the second gives birth to the level
    let mut h = FunLocal::new(0, usize::MAX);
    let s = sym(level_world());
    let lv = build_levels_funnel(&s, &fw.sig.lv, Side::Long, &mut h);
    assert_eq!(lv.len(), 1);
    assert_eq!(
        [funnel::PIV, funnel::TRY, funnel::SMALL, funnel::BORN].map(|i| n(&h, i)),
        [2, 2, 1, 1]
    );
    // the period is outside the level minutes — no counters
    let mut out = FunLocal::new(0, 10);
    assert_eq!(run(approach_world(Some(BORN + 12)), Some(&mut out)), plain);
    assert_eq!(out.n[funnel::ALIVE], 0);
}

// ───────────────────────── kd: dead zone of the broken pivot (TK-774) ─────────────────────────

const KD_BASE: [(&str, &str); 5] = [
    ("lm", "1"),
    ("lz", "1"),
    ("pp", "1"),
    ("li", "1"),
    ("lr", "1"),
];

fn kd_keys(kd: &'static str, extra: &[(&'static str, &'static str)]) -> Params {
    let mut k = KD_BASE.to_vec();
    k.push(("kd", kd));
    k.extend_from_slice(extra);
    with_keys(&k)
}

/// Bars `HB + i`: (maximum, close); empty bars — «low». `top(h)` — a maximum pivot `h`; `pair(h, cl)` — two equal bars in a row (not a pivot); `at` — position in `spec`.
fn kd_world(len: usize, set: &[(usize, (f64, f64))]) -> Cols {
    let mut spec = vec![(98.0, 97.6); len];
    spec[0] = (99.0, 98.6);
    for (i, v) in set {
        spec[*i] = *v;
    }
    bars_world(&spec)
}

const TOP: (f64, f64) = (100.0, 99.6);
const AFTER: (f64, f64) = (98.5, 98.1);
const WICK: (f64, f64) = (100.10, 99.7);

/// XNY 21.10: pivot A (bar 1), the price went through it (a pair of bars 3–4 with high 100.10 — a pierce greater than the tolerance 0.05, closes under the price), pivot B at the same price (bar 7).
fn xny_world() -> Cols {
    kd_world(
        12,
        &[
            (1, TOP),
            (2, AFTER),
            (3, WICK),
            (4, WICK),
            (5, AFTER),
            (7, TOP),
            (8, AFTER),
        ],
    )
}

#[test]
fn kd_pivot_at_the_price_of_a_pierced_pivot_forms_no_setup() {
    let (off, on) = (kd_keys("0", &[]), kd_keys("1", &[]));
    // kd = 0 (base, TK-787): the broken A is discarded, B alone — no level (earlier B built the main level through A, as in XNY)
    assert!(levels_of(xny_world(), &off, Side::Long).is_empty());
    // kd = 1: A is broken before the birth of the group — no level
    assert!(levels_of(xny_world(), &on, Side::Long).is_empty());
    // short: mirror
    assert!(levels_of(mirror(&xny_world(), 200.0), &off, Side::Short).is_empty());
    assert!(levels_of(mirror(&xny_world(), 200.0), &on, Side::Short).is_empty());
    // a pierce within the tolerance (high 100.05, one price tick) does not break the pivot — the level is born with kd too
    let tol = (100.05, 99.7);
    let w = kd_world(
        12,
        &[
            (1, TOP),
            (2, AFTER),
            (3, tol),
            (4, tol),
            (5, AFTER),
            (7, TOP),
            (8, AFTER),
        ],
    );
    assert_eq!(levels_of(w, &on, Side::Long).len(), 1);
    // no breakout at all — the same
    let w = kd_world(
        12,
        &[(1, TOP), (2, AFTER), (5, AFTER), (7, TOP), (8, AFTER)],
    );
    assert_eq!(levels_of(w.clone(), &off, Side::Long).len(), 1);
    assert_eq!(levels_of(w, &on, Side::Long).len(), 1);
}

#[test]
fn kd_a_pivot_closed_through_is_broken_too() {
    // close of the hourly bar beyond the price of A (100.15 > 100.00 + tolerance): in the base (kd = 0) A is discarded, B and C give a level; with kd = 1 A is broken, the group with it is dead
    let beyond = (100.20, 100.15);
    let w = || {
        kd_world(
            16,
            &[
                (1, TOP),
                (2, AFTER),
                (3, beyond),
                (4, beyond),
                (5, AFTER),
                (7, TOP),
                (8, AFTER),
                (10, TOP),
                (11, AFTER),
            ],
        )
    };
    let lv = levels_of(w(), &kd_keys("0", &[]), Side::Long);
    assert_eq!(lv.len(), 1);
    assert_eq!(lv[0].born as usize, (HB + 12) * 60, "на C");
    assert!(levels_of(w(), &kd_keys("1", &[]), Side::Long).is_empty());
}

#[test]
fn kd_the_dead_zone_holds_for_later_pivots() {
    // third pivot C at the same price (bar 10): kd = 1 — the zone is still dead, A is among the free ones as a marker; base — A is discarded, the fresh pair B, C builds the level
    let w = || {
        kd_world(
            14,
            &[
                (1, TOP),
                (2, AFTER),
                (3, WICK),
                (4, WICK),
                (5, AFTER),
                (7, TOP),
                (8, AFTER),
                (10, TOP),
                (11, AFTER),
            ],
        )
    };
    assert_eq!(levels_of(w(), &kd_keys("0", &[]), Side::Long).len(), 1);
    assert!(levels_of(w(), &kd_keys("1", &[]), Side::Long).is_empty());
}

#[test]
fn kd_the_dead_zone_lasts_l_days_from_the_break() {
    // l = 1 day (24 bars). A (bar 1) is broken at bar 20 (pair 20–21), B (bar 24), D — bar 30 or 45. The zone is dead until «breakout + 24 bars» = bar 44
    let build = |d: usize| {
        kd_world(
            d + 4,
            &[
                (1, TOP),
                (2, AFTER),
                (20, WICK),
                (21, WICK),
                (22, AFTER),
                (24, TOP),
                (25, AFTER),
                (d, TOP),
                (d + 1, AFTER),
            ],
        )
    };
    let on = kd_keys("1", &[("l_days", "1")]);
    // D at bar 30: A is already older than a day from the confirmation (bar 2 + 24 = 26), but was broken recently — the marker is alive, the group is dead
    assert!(levels_of(build(30), &on, Side::Long).is_empty());
    // D at bar 45: more than a day has passed since the breakout — no marker, B and D give a level at D
    let lv = levels_of(build(45), &on, Side::Long);
    assert_eq!(lv.len(), 1);
    assert_eq!(lv[0].born as usize, (HB + 47) * 60);
    // in the base (kd = 0) A is discarded — D at bar 30 gives a level with B
    assert!(!levels_of(build(30), &kd_keys("0", &[("l_days", "1")]), Side::Long).is_empty());
}

#[test]
fn kd_a_level_ended_by_a_pierce_leaves_its_broken_pivots_as_dead_zone_markers() {
    // L = {A 100.15; B 100.00}; the pair of bars 8–9 (100.10) pierces the main B (A is untouched); lr returns A to the free ones; C (bar 12) at the price of B:
    // in the base (kd = 0) — a new level {C, A}; with kd = 1 — B is broken and stays as a marker, the group {C, B, A} is dead
    let w = || {
        kd_world(
            16,
            &[
                (1, (100.15, 99.75)),
                (2, AFTER),
                (4, TOP),
                (5, AFTER),
                (8, WICK),
                (9, WICK),
                (12, TOP),
                (13, AFTER),
            ],
        )
    };
    let off = levels_of(w(), &kd_keys("0", &[]), Side::Long);
    assert_eq!(off.len(), 2);
    assert_eq!((off[0].end as usize, off[0].why), ((HB + 9) * 60, 2));
    let on = levels_of(w(), &kd_keys("1", &[]), Side::Long);
    assert_eq!(on.len(), 1, "новый уровень в пробитой зоне не рождается");
    assert_eq!(on[0].born, off[0].born);
    assert_eq!((on[0].end, on[0].why), (off[0].end, 2));
}

#[test]
fn kd_requires_lm_and_changes_the_cache_key() {
    let mut p = lv_params();
    p.set("kd", "1").expect("ключ");
    assert!(p.validate().is_err(), "kd без lm = 1");
    let on = kd_keys("1", &[]);
    let off = kd_keys("0", &[]);
    assert_ne!(cfg_key_text(&on.sig), cfg_key_text(&off.sig));
    assert!(!cfg_key_text(&off.sig).contains("kd"));
}

// ───────────────────────── kd = 0: a broken pivot is only discarded — base (TK-783, TK-787, В-237) ─────────────────────────

/// USELESS 04–05.11: pivot A (bar 1) is pierced (pair 3–4), B (bar 7) and C (bar 10) are fresh pivots at the same price after the pierce
fn useless_world() -> Cols {
    kd_world(
        14,
        &[
            (1, TOP),
            (2, AFTER),
            (3, WICK),
            (4, WICK),
            (5, AFTER),
            (7, TOP),
            (8, AFTER),
            (10, TOP),
            (11, AFTER),
        ],
    )
}

#[test]
fn kd0_drops_the_pierced_pivot_and_the_fresh_pair_builds_a_level() {
    // base (kd = 0): A is discarded — at B no level (one fresh pivot; earlier B built the level through the pierced A, as #54 USELESS 05.11 05:20), at C — level {B, C}
    // kd = 1: A is a dead-zone marker for l days, no setup at all; kd = 2 — the former name of the base, the same result
    let on = kd_keys("0", &[]);
    assert!(levels_of(useless_world(), &kd_keys("1", &[]), Side::Long).is_empty());
    for (w, side) in [
        (useless_world(), Side::Long),
        (mirror(&useless_world(), 200.0), Side::Short),
    ] {
        for keys in [&on, &kd_keys("2", &[])] {
            let lv = levels_of(w.clone(), keys, side);
            assert_eq!(lv.len(), 1, "{side:?}");
            assert_eq!(lv[0].born as usize, (HB + 12) * 60, "на C");
            assert_eq!(lv[0].segs[0].1, px(100.0));
            let mut m = lv[0].mem[0].clone();
            m.sort_unstable();
            let b = |i: usize| (HB + i) as u32;
            assert_eq!(m.iter().map(|x| x.0).collect::<Vec<_>>(), vec![b(7), b(10)]);
        }
    }
    // an inner pivot broken by a pierce does not enter the group: 100.15 pierces 100.00 — no pair (`lm = 1`, no zakol)
    let w = || pivots_world(100.0, 100.15, None);
    let lm = |kd: &str| with_keys(&[("lm", "1"), ("kd", kd)]);
    assert!(levels_of(w(), &lm("0"), Side::Long).is_empty());
    assert!(levels_of(w(), &lm("2"), Side::Long).is_empty());
}

#[test]
fn kd0_a_level_ended_by_a_pierce_does_not_veto_a_fresh_pair() {
    // world `kd_a_level_ended…`: L = {A 100.15; B 100.00}, B is pierced (bars 8–9), C (bar 12) at the price of B. kd = 1 — no new level; base — B is discarded, {C, A} builds the level
    let w = || {
        kd_world(
            16,
            &[
                (1, (100.15, 99.75)),
                (2, AFTER),
                (4, TOP),
                (5, AFTER),
                (8, WICK),
                (9, WICK),
                (12, TOP),
                (13, AFTER),
            ],
        )
    };
    let on = levels_of(w(), &kd_keys("0", &[]), Side::Long);
    assert_eq!(on.len(), 2);
    assert_eq!((on[0].end as usize, on[0].why), ((HB + 9) * 60, 2));
    let alias = levels_of(w(), &kd_keys("2", &[]), Side::Long);
    assert_eq!(
        alias
            .iter()
            .map(|l| (l.born, l.end, l.why))
            .collect::<Vec<_>>(),
        on.iter()
            .map(|l| (l.born, l.end, l.why))
            .collect::<Vec<_>>()
    );
}

#[test]
fn kd2_is_an_alias_of_kd0_and_kd_stays_0_1() {
    let (k0, k1, k2) = (kd_keys("0", &[]), kd_keys("1", &[]), kd_keys("2", &[]));
    let t = |p: &Params| cfg_key_text(&p.sig);
    assert!(t(&k1).contains(",kd=true"), "kd = 1 — прежний отпечаток");
    assert_eq!(t(&k0), t(&k2), "kd = 2 — то же, что kd = 0");
    assert_eq!(k2.sig.lv.kd, 0);
    let mut p = lv_params();
    for (k, v) in KD_BASE {
        p.set(k, v).expect("ключ");
    }
    p.set("kd", "3").expect("ключ");
    assert!(p.validate().is_err(), "kd = 3");
    // old graphs with kd = 2 without lm = 1 (a base without pivot statuses) are not an error
    let mut p = lv_params();
    p.set("kd", "2").expect("ключ");
    assert!(p.validate().is_ok(), "kd = 2 принимается как 0");
}
