//! TK-855 (`P42_WATCH`, paper bot «Под наблюдением»): levels alive at the coin's last data minute — a sink of the candidate pass that does not change
//! the candidates; a level killed by a pierce is not watched; `signals_for_coin` fills only the counters that asked for it.

use super::*;
use crate::breakout::tick::Watch;

/// Candidates and alive levels of one job (`candidates_group` with and without the sink — the candidates must be equal).
fn watched(c: Cols, p: &Params, side: Side) -> (Vec<usize>, Vec<Watch>) {
    let s = sym(c);
    let lv = build_levels(&s, &p.sig.lv, side);
    let (plain, _) = cands_fg(&s, &lv, &p.sig, side);
    let (mut outs, mut fg, mut w) = ([Vec::new()], [[0u64; 4]], Vec::new());
    candidates_group(
        &s,
        &lv,
        &[&p.sig],
        side,
        &mut outs,
        &mut fg,
        CandOpts {
            watch: Some(&mut w),
            ..CandOpts::default()
        },
    );
    let [o] = outs;
    let t = |v: &[crate::breakout::tick::Cand]| v.iter().map(|c| c.t as usize).collect::<Vec<_>>();
    assert_eq!(t(&o), t(&plain), "the sink does not change the candidates");
    (t(&o), w)
}

/// World `fg` (built for `fg = 0.5`; the jobs run with `fg = 0` — a pierce kills forever) with the data cut at minute `cut` (minutes `≥ cut` — holes, as a live day before its end).
fn cut_world(cut: usize) -> Cols {
    let (mut c, _, _) = fg_world(&fg_params(500), FG_PIERCE, 4, -0.5);
    for m in cut..c.o.len() {
        (c.o[m], c.h[m], c.l[m], c.c[m]) = (0, 0, 0, 0);
    }
    c
}

#[test]
fn watch_lists_the_level_alive_at_the_last_data_minute_and_drops_it_after_the_pierce() {
    let p = fg_params(0);
    let (_, a, _) = fg_world(&fg_params(500), FG_PIERCE, 4, -0.5);
    for (side, mir) in [(Side::Long, false), (Side::Short, true)] {
        let prep = |c: Cols| if mir { mirror(&c, 200.0) } else { c };
        let lvl = px(if mir { 99.975 } else { 100.025 });
        // data up to the minute before the pierce: the level is alive, its price, zone and the close of the last minute
        let c = prep(cut_world(a));
        let close = c.c[a - 1];
        let (_, w) = watched(c, &p, side);
        let x = w
            .iter()
            .find(|x| x.px_e8 == lvl)
            .unwrap_or_else(|| panic!("{side:?}: the level is watched: {w:?}"));
        assert_eq!((x.last as usize, x.close_e8), (a - 1, close), "{side:?}");
        assert!(x.set as usize >= BORN && x.set < x.last, "{side:?}: {x:?}");
        let z = x.zone_e8.expect("zone e has a price bound");
        // long breaks up — the zone is below the level; short — above
        assert!(
            if mir { z > lvl } else { z < lvl },
            "{side:?}: zone {z} level {lvl}"
        );
        // the whole world: the pierce at A kills the level (pk) — not watched, and the last data minute is later
        let (_, w2) = watched(
            prep(fg_world(&fg_params(500), FG_PIERCE, 4, -0.5).0),
            &p,
            side,
        );
        assert!(w2.iter().all(|x| x.px_e8 != lvl), "{side:?}: {w2:?}");
    }
}

#[test]
fn watch_reaches_only_the_counters_that_asked_and_every_job_of_the_group() {
    let p = fg_params(0);
    let (_, a, _) = fg_world(&fg_params(500), FG_PIERCE, 4, -0.5);
    let s = sym(cut_world(a));
    let src = MemSrc(HashMap::new());
    let jobs = vec![(p.sig.clone(), Side::Long), (p.sig.clone(), Side::Long)];
    let mut outs = vec![Vec::new(), Vec::new()];
    let mut ctrs = vec![TickCtr::default(), TickCtr::default()];
    signals_for_coin(&s, 7, &jobs, &src, &mut outs, &mut ctrs);
    assert!(ctrs.iter().all(|c| c.watch.is_none()), "off by default");
    let on = TickCtr {
        watch: Some(Vec::new()),
        ..TickCtr::default()
    };
    let mut outs = vec![Vec::new(), Vec::new()];
    let mut ctrs = vec![on.clone(), on];
    signals_for_coin(&s, 7, &jobs, &src, &mut outs, &mut ctrs);
    let w0 = ctrs[0].watch.clone().expect("on");
    assert!(
        w0.iter().any(|(si, x)| *si == 7 && x.px_e8 == px(100.025)),
        "{w0:?}"
    );
    assert_eq!(
        ctrs[1].watch.as_ref(),
        Some(&w0),
        "the second job of the group"
    );
    // adding the counters of coins keeps the order
    let mut sum = TickCtr::default();
    sum.add(&ctrs[0]);
    sum.add(&ctrs[1]);
    assert_eq!(sum.watch.map(|v| v.len()), Some(2 * w0.len()));
}

#[test]
fn watch_never_lists_a_version_that_becomes_fresh_after_the_data_ends() {
    let p = fg_params(0);
    let (_, a, _) = fg_world(&fg_params(500), FG_PIERCE, 4, -0.5);
    for cut in BORN.saturating_sub(120)..a {
        let c = cut_world(cut);
        let (_, w) = watched(c, &p, Side::Long);
        for x in &w {
            assert!(x.set <= x.last, "cut {cut}: {x:?}");
        }
    }
}
