//! Step 0: how much way is left, what an entry at the true end would see, and the sticks printed for a check by hand.

use std::fmt::Write as _;

use super::read::{pct, share, One, Row};
use super::stick::{First, Kind, BACK_MS, LEVELS, NAMES};
use super::store::{LOTS, MAIN, WIDE};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};

/// The walk without inertia at a new extreme: `left` under a tenth, over a quarter, its median.
pub const WALK: [f64; 3] = [17.4, 64.0, 0.414];

pub fn q(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    let k = usize_from_f64((p * f64_from_usize(v.len().saturating_sub(1))).round());
    v.get(k).copied().unwrap_or(f64::NAN)
}

const SIDES: [(&str, i64); 3] = [("both", 0), ("rises", 1), ("falls", -1)];
const LISTS: [(&str, u8); 2] = [("5%", MAIN), ("2.5%", WIDE)];

fn sticks(all: &[One], list: u8, side: i64) -> impl Iterator<Item = &One> {
    all.iter()
        .filter(move |s| s.list == list && (side == 0 || s.d == side))
}

fn rows(all: &[One], list: u8, side: i64, kind: Kind, level: Option<f64>) -> Vec<&Row> {
    sticks(all, list, side)
        .flat_map(|s| s.rows.iter())
        .filter(|r| r.m.kind == kind && level.is_none_or(|l| (r.m.level - l).abs() < 1e-9))
        .collect()
}

pub fn counts(all: &[One]) -> String {
    let mut s = String::from("list\tsticks\tend_half\tend_quiet\tend_tape\tmedian_len_ms\tmedian_final_way_pct\tmoments_ext\tmoments_bounce1\tmoments_bounce2\n");
    for (name, list) in [("5%", MAIN), ("2.5%", WIDE), ("lots", LOTS)] {
        let v: Vec<&One> = sticks(all, list, 0).collect();
        let why = |w| v.iter().filter(|x| x.stick.why == w).count();
        let mut len: Vec<f64> = v
            .iter()
            .map(|x| f64_from_i64(x.stick.t_far - x.stick.t0))
            .collect();
        let mut way: Vec<f64> = v.iter().map(|x| 100.0 * x.way).collect();
        let n = |k| rows(all, list, 0, k, None).len();
        let _ = writeln!(
            s,
            "{name}\t{}\t{}\t{}\t{}\t{:.0}\t{:.2}\t{}\t{}\t{}",
            v.len(),
            why(super::stick::EndWhy::Half),
            why(super::stick::EndWhy::Quiet),
            why(super::stick::EndWhy::Tape),
            q(&mut len, 0.5),
            q(&mut way, 0.5),
            n(Kind::Ext),
            n(Kind::Bounce1),
            n(Kind::Bounce2)
        );
    }
    s
}

pub fn inertia(all: &[One]) -> String {
    let mut s = String::from("list\tside\tlevel\tn\tleft_under_0.1_pct\twalk\tleft_over_0.25_pct\twalk\tleft_median\twalk\tleft_p75\tleft_p90\tpassed_pct\tover_before_arrival_mean\tstop_first_of_passed_pct\tneither_of_passed_pct\n");
    for (name, list) in LISTS {
        for (side, d) in SIDES {
            for level in LEVELS {
                let v = rows(all, list, d, Kind::Ext, Some(level));
                if v.is_empty() {
                    continue;
                }
                let n = v.len();
                let mut left: Vec<f64> = v.iter().map(|r| r.a.left).collect();
                let under = left.iter().filter(|&&x| x < 0.1).count();
                let over = left.iter().filter(|&&x| x > 0.25).count();
                let passed: Vec<&&Row> = v.iter().filter(|r| r.a.fill.is_some()).collect();
                let over4 = passed.iter().map(|r| r.a.over4).sum::<f64>()
                    / f64_from_usize(passed.len().max(1));
                let count = |f: First| passed.iter().filter(|r| r.a.first == Some(f)).count();
                let _ = writeln!(
                    s,
                    "{name}\t{side}\t{level}\t{n}\t{}\t{:.0}\t{}\t{:.0}\t{:.3}\t{:.2}\t{:.3}\t{:.3}\t{}\t{:.3}\t{}\t{}",
                    pct(share(under, n)),
                    WALK[0],
                    pct(share(over, n)),
                    WALK[1],
                    q(&mut left, 0.5),
                    WALK[2],
                    q(&mut left, 0.75),
                    q(&mut left, 0.9),
                    pct(share(passed.len(), n)),
                    over4,
                    pct(share(count(First::Stop), passed.len())),
                    pct(share(count(First::Neither), passed.len()))
                );
            }
        }
    }
    // of the way left at `ext` among the passed, how much was over before the order could stand
    for (name, list) in LISTS {
        let v = rows(all, list, 0, Kind::Ext, None);
        let passed: Vec<&&Row> = v.iter().filter(|r| r.a.fill.is_some()).collect();
        let left: f64 = passed.iter().fold(0.0, |a, r| a + r.a.left);
        let over: f64 = passed.iter().fold(0.0, |a, r| a + r.a.over4.min(r.a.left));
        let some = passed.iter().filter(|r| r.a.over4 > 0.0).count();
        let _ = writeln!(
            s,
            "# {name}: of the way left of {} passed moments at `ext`, {:.1} % was over before T + 4 ms, some of it in {} % of them",
            passed.len(),
            100.0 * over / left.max(f64::MIN_POSITIVE),
            pct(share(some, passed.len()))
        );
    }
    s
}

pub fn bounce(all: &[One]) -> String {
    let mut s = String::from("list\tside\treturn_pct\tlevel\tn\tnot_passed_pct\twalk_2b_w_pct\tleft_median\tleft_p75\tleft_p90\tlast_pct\n");
    for (name, list) in LISTS {
        for (side, d) in SIDES {
            for (kind, b) in [(Kind::Bounce1, 1.0), (Kind::Bounce2, 2.0)] {
                for level in std::iter::once(None).chain(LEVELS.into_iter().map(Some)) {
                    let v = rows(all, list, d, kind, level);
                    if v.is_empty() {
                        continue;
                    }
                    let n = v.len();
                    let mut left: Vec<f64> = v.iter().map(|r| r.a.left).collect();
                    let walk = v
                        .iter()
                        .map(|r| (2.0 * b / (100.0 * r.way)).min(1.0))
                        .sum::<f64>()
                        / f64_from_usize(n);
                    let none = v.iter().filter(|r| r.a.fill.is_none()).count();
                    let last = left.iter().filter(|&&x| x <= 0.0).count();
                    let _ = writeln!(
                        s,
                        "{name}\t{side}\t{b:.0}\t{}\t{n}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{}",
                        level.map_or_else(|| "all".to_string(), |l| l.to_string()),
                        pct(share(none, n)),
                        pct(walk),
                        q(&mut left, 0.5),
                        q(&mut left, 0.75),
                        q(&mut left, 0.9),
                        pct(share(last, n))
                    );
                }
            }
        }
    }
    s
}

/// The way back: an entry at the true end against one at the live order's fill, one stick a row of the 2 % bounce.
pub fn back(all: &[One]) -> String {
    let mut s = String::from("side\tentry\twithin_s\tn\tback_median_pct\tback_p75_pct\tback_median_stops\tbefore_stop_median_pct\tbefore_stop_median_stops\tstopped_pct\n");
    for (side, d) in SIDES {
        for (entry, live) in [("true_end", false), ("live_extreme", true)] {
            for (k, h) in BACK_MS.iter().enumerate() {
                let (mut best, mut stops, mut safe, mut safe_stops) =
                    (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                let mut stopped = 0usize;
                for o in sticks(all, MAIN, d) {
                    for r in o.rows.iter().filter(|r| r.m.kind == Kind::Bounce2) {
                        let got = if live { &r.back_live } else { &r.back };
                        let Some((b, s2, hit)) = got.get(k).copied().flatten() else {
                            continue;
                        };
                        // a stop is a quarter of the way of the entry
                        let way = if live { r.way } else { o.way };
                        let stop_pct = 100.0 * way / 4.0;
                        best.push(b);
                        stops.push(b / stop_pct);
                        safe.push(s2);
                        safe_stops.push(s2 / stop_pct);
                        stopped += usize::from(hit);
                    }
                }
                let n = best.len();
                let _ = writeln!(
                    s,
                    "{side}\t{entry}\t{}\t{n}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}",
                    h / 1000,
                    q(&mut best, 0.5),
                    q(&mut best, 0.75),
                    q(&mut stops, 0.5),
                    q(&mut safe, 0.5),
                    q(&mut safe_stops, 0.5),
                    pct(share(stopped, n))
                );
            }
        }
    }
    s
}

/// The sticks of POWERUSDT of 11 December 14:25:24 and 7 December 05:23:03 (GMT+4) and three more of the main list, moment by moment.
pub fn hand(all: &[One]) -> String {
    let at = |day: i64, h: i64, m: i64, s: i64| {
        (super::read::DAY0 + day) * super::read::DAY_MS + ((h - 4) * 3_600 + m * 60 + s) * 1_000
    };
    let main: Vec<&One> = all.iter().filter(|s| s.list == MAIN).collect();
    let mut picked: Vec<&One> = [at(71, 14, 25, 24), at(67, 5, 23, 3)]
        .iter()
        .filter_map(|&t| {
            main.iter()
                .filter(|s| s.sym == "POWERUSDT" && s.rise() && (s.t_blow - t).abs() < 60_000)
                .min_by_key(|s| (s.t_blow - t).abs())
                .copied()
        })
        .collect();
    let ext_rows = |s: &&One| s.rows.len();
    picked.extend(
        main.iter()
            .filter(|s| !s.rise())
            .max_by_key(|s| ext_rows(s))
            .copied(),
    );
    picked.extend(main.iter().skip(1_000).find(|s| s.rows.len() >= 3).copied());
    picked.extend(main.iter().skip(2_500).find(|s| s.rows.len() >= 2).copied());
    let mut out = String::new();
    for s in picked {
        let _ = writeln!(
            out,
            "# {} {} t_blow {} ref {} t0 {} far {} t_far {} t_end {} {:?} way {:.3} %",
            s.sym,
            if s.rise() { "rise" } else { "fall" },
            s.t_blow,
            s.ref_p,
            s.stick.t0,
            s.stick.far,
            s.stick.t_far,
            s.stick.t_end,
            s.stick.why,
            100.0 * s.way
        );
        for r in &s.rows {
            let marks: Vec<String> = NAMES
                .iter()
                .zip(r.marks)
                .filter_map(|(n, v)| v.map(|v| format!("{n}={v:.4}")))
                .collect();
            let _ = writeln!(
                out,
                "{:?} level {} T {} ext {} fill {} first {:?} left {:.3} over4 {:.3} | {}",
                r.m.kind,
                r.m.level,
                r.m.t,
                r.m.ext,
                r.a.fill.is_some(),
                r.a.first,
                r.a.left,
                r.a.over4,
                marks.join(" ")
            );
        }
    }
    out
}
