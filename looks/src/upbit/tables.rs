//! The tables of `alpha-look upbit`: every pair, the counted rows, what stands behind the notices, the word.

use super::measure::{First, Left, BARRIERS};
use super::{stat, Pair, Read, STARTS, TAKER_STARTS};
use crate::notices::{join, utc, Blow};
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

const KINDS: [&str; 6] = [
    "won",
    "other_new",
    "delist",
    "caution",
    "urge",
    "caution_off",
];
const WINDOWS: [(&str, i64); 4] = [
    ("5s", 5_000),
    ("60s", 60_000),
    ("10min", 600_000),
    ("60min", 3_600_000),
];
/// the word's least number of decided pairs, its share and its p
const DECIDED: usize = 10;
const SHARE_PCT: usize = 65;
const P_MAX: f64 = 0.05;

fn barrier_name(k: usize) -> String {
    let (up, down) = BARRIERS.get(k).copied().unwrap_or_default();
    format!("+{}/-{}", tenth(up), tenth(down))
}

fn tenth(per_mille: i64) -> String {
    if per_mille % 10 == 0 {
        (per_mille / 10).to_string()
    } else {
        format!("{}.{}", per_mille / 10, per_mille % 10)
    }
}

fn median(mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    let got = if v.len() % 2 == 1 {
        v.get(mid).copied()
    } else {
        v.get(mid.wrapping_sub(1))
            .zip(v.get(mid))
            .map(|(a, b)| (a + b) / 2.0)
    };
    got.map_or_else(|| "-".into(), |x| format!("{x:+.2}"))
}

fn count(v: &[(u64, Left)], barrier: usize) -> (usize, usize, usize, Vec<(u64, bool)>) {
    let mut out = (0, 0, 0, Vec::new());
    for (id, l) in v {
        match l.first.get(barrier) {
            Some(First::Up) => {
                out.0 += 1;
                out.3.push((*id, true));
            }
            Some(First::Down) => {
                out.1 += 1;
                out.3.push((*id, false));
            }
            _ => out.2 += 1,
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Notice,
    OtherDays,
    OwnJumps,
}

impl Source {
    fn name(self) -> &'static str {
        match self {
            Source::Notice => "notice",
            Source::OtherDays => "other_days",
            Source::OwnJumps => "own_jumps",
        }
    }

    fn of(self, r: &Read, start: usize) -> Vec<Left> {
        match self {
            Source::Notice => r.left.get(start).copied().flatten().into_iter().collect(),
            Source::OtherDays => r.other.get(start).cloned().unwrap_or_default(),
            Source::OwnJumps => r.own.get(start).cloned().unwrap_or_default(),
        }
    }
}

fn row(
    out: &mut String,
    name: &str,
    set: &[(&Pair, &Read)],
    source: Source,
    start: usize,
    barrier: usize,
) {
    let v: Vec<(u64, Left)> = set
        .iter()
        .flat_map(|(p, r)| source.of(r, start).into_iter().map(move |l| (p.id, l)))
        .collect();
    let pairs = set
        .iter()
        .filter(|(_, r)| !source.of(r, start).is_empty())
        .count();
    let (up, down, neither, decided) = count(&v, barrier);
    let share = (up + down > 0).then(|| 100.0 * f64_from_usize(up) / f64_from_usize(up + down));
    let bets = (source == Source::Notice).then(|| stat::by_notice(&decided));
    let p =
        (source == Source::Notice && up + down > 0).then(|| stat::tail(up, up + down, 1.0 / 3.0));
    let ways: Vec<String> = (0..4)
        .map(|i| median(v.iter().filter_map(|(_, l)| l.at.get(i).copied()).collect()))
        .collect();
    let _ = writeln!(
        out,
        "{name}\t{}\t{}\t{}\t{pairs}\t{}\t{up}\t{down}\t{neither}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t-\t-\t-\t-",
        source.name(),
        STARTS.get(start).copied().unwrap_or_default(),
        barrier_name(barrier),
        v.len(),
        share.map_or_else(|| "-".into(), |x| format!("{x:.0}")),
        p.map_or_else(|| "-".into(), |x| format!("{x:.4}")),
        bets.map_or_else(
            || "-".into(),
            |(u, d, tied)| format!("{u}/{d} (tied {tied})")
        ),
        bets.filter(|&(_, d, _)| d > 0).map_or_else(
            || "-".into(),
            |(u, d, _)| format!("{:.4}", stat::tail(u, d, 1.0 / 3.0))
        ),
        ways.join("\t"),
        median(v.iter().map(|(_, l)| l.for_pct).collect()),
        median(v.iter().map(|(_, l)| l.against_pct).collect()),
    );
}

fn size(r: &Read) -> f64 {
    r.jump.map_or(0.0, |j| j.pct.abs())
}

/// Our own price: the ways from the first taker print of our side, over the pairs that have one.
fn taker_row(out: &mut String, name: &str, set: &[(&Pair, &Read)], k: usize) {
    let v: Vec<(i64, Left)> = set
        .iter()
        .filter_map(|(_, r)| r.taker.get(k).copied().flatten())
        .collect();
    let start = TAKER_STARTS
        .get(k)
        .and_then(|&i| STARTS.get(i))
        .copied()
        .unwrap_or_default();
    let col = |f: &dyn Fn(&Left) -> Option<f64>| -> Vec<f64> {
        v.iter().filter_map(|(_, l)| f(l)).collect()
    };
    let ways: Vec<String> = (0..4)
        .map(|i| median(col(&|l| l.at.get(i).copied())))
        .collect();
    let at_60 = col(&|l| l.at.get(3).copied());
    let lowest = |x: Vec<f64>| {
        x.into_iter()
            .min_by(f64::total_cmp)
            .map_or_else(|| "-".into(), |x| format!("{x:+.2}"))
    };
    let mut late: Vec<i64> = v.iter().map(|&(ms, _)| ms).collect();
    late.sort_unstable();
    let _ = writeln!(
        out,
        "{name}\ttaker\t{start}\t-\t{}\t{}\t-\t-\t-\t-\t-\t-\t-\t{}\t{}\t{}\t{}\t{}/{}\t{}\t{}",
        v.len(),
        v.len(),
        ways.join("\t"),
        median(col(&|l| Some(l.for_pct))),
        median(col(&|l| Some(l.against_pct))),
        show(late.get(late.len() / 2).copied()),
        at_60.iter().filter(|&&x| x > 0.0).count(),
        at_60.len(),
        lowest(at_60.clone()),
        lowest(col(&|l| Some(l.against_pct))),
    );
}

/// The subsets of a kind's pairs the page asks beside the word.
fn sets<'a>(all: &[(&'a Pair, &'a Read)]) -> Vec<(String, Vec<(&'a Pair, &'a Read)>)> {
    let mut sizes: Vec<f64> = all.iter().map(|(_, r)| size(r)).collect();
    sizes.sort_by(f64::total_cmp);
    let mid = sizes.get(sizes.len() / 2).copied().unwrap_or(0.0);
    let largest = all
        .iter()
        .enumerate()
        .max_by(|a, b| size(a.1 .1).total_cmp(&size(b.1 .1)))
        .map(|(k, _)| k);
    let pick = |f: &dyn Fn(usize, &Read) -> bool| -> Vec<(&'a Pair, &'a Read)> {
        all.iter()
            .enumerate()
            .filter(|(k, (_, r))| f(*k, r))
            .map(|(_, x)| *x)
            .collect()
    };
    vec![
        (
            "step<0.01%".into(),
            pick(&|_, r| r.step > 0.0 && r.step < 0.0001),
        ),
        ("step>=0.01%".into(), pick(&|_, r| r.step >= 0.0001)),
        (format!("jump<{mid:.2}%"), pick(&|_, r| size(r) < mid)),
        (format!("jump>={mid:.2}%"), pick(&|_, r| size(r) >= mid)),
        ("largest_out".into(), pick(&|k, _| Some(k) != largest)),
        ("still_before".into(), pick(&|_, r| !r.moved_before)),
        ("moved_before".into(), pick(&|_, r| r.moved_before)),
    ]
}

/// The pairs of a kind that moved 1 % within 120 s.
fn moved<'a>(pairs: &'a [Pair], reads: &'a [Read], kind: &str) -> Vec<(&'a Pair, &'a Read)> {
    pairs
        .iter()
        .zip(reads)
        .filter(|(p, r)| p.kind == kind && r.h.is_some())
        .collect()
}

pub fn rows(pairs: &[Pair], reads: &[Read]) -> String {
    let mut out = String::from("kind_set\tsource\tfrom_h_s\tbarrier\tpairs\tstarts\tup\tdown\tneither\tshare_up_pct\tp_pairs\tnotices_up/decided\tp_notices\tmed_way_1m\tmed_way_5m\tmed_way_30m\tmed_way_60m\tmed_for_60m\tmed_against_60m\tmed_taker_late_ms\tover0_at_60m\tleast_at_60m\tfurthest_against\n");
    for kind in KINDS {
        let all = moved(pairs, reads, kind);
        if all.is_empty() {
            continue;
        }
        for source in [Source::Notice, Source::OtherDays, Source::OwnJumps] {
            for start in 0..STARTS.len() {
                for barrier in 0..BARRIERS.len() {
                    row(
                        &mut out,
                        &format!("{kind}:all"),
                        &all,
                        source,
                        start,
                        barrier,
                    );
                }
            }
        }
        if kind == "won" || kind == "other_new" {
            for k in 0..TAKER_STARTS.len() {
                taker_row(&mut out, &format!("{kind}:all"), &all, k);
            }
        }
        for (name, set) in sets(&all) {
            row(
                &mut out,
                &format!("{kind}:{name}"),
                &set,
                Source::Notice,
                1,
                0,
            );
        }
    }
    out
}

fn show(x: Option<i64>) -> String {
    x.map_or_else(|| "-".into(), |x| x.to_string())
}

fn letter(f: First) -> &'static str {
    match f {
        First::Up => "up",
        First::Down => "down",
        First::Neither => "neither",
    }
}

pub fn per_pair(pairs: &[Pair], reads: &[Read]) -> String {
    let mut out = String::from("id\tcoin\tkind\tstamp_utc\tstep_pct\tno_print_before\tmoved_1pct_before\th_ms\th2_ms\tjump_pct_news\tjump_prints\tjump_prints_half");
    for s in STARTS {
        let _ = write!(out, "\tw1m_{s}s\tw5m_{s}s\tw30m_{s}s\tw60m_{s}s\tfor_{s}s\tagainst_{s}s\tb3_{s}s\tb2_{s}s\tb5_{s}s");
    }
    out.push_str("\tother_n\tother_up\tother_down\town_found\town_n\town_up\town_down");
    for i in TAKER_STARTS {
        let s = STARTS.get(i).copied().unwrap_or_default();
        let _ = write!(out, "\ttk_late_ms_{s}s\ttk_w1m_{s}s\ttk_w5m_{s}s\ttk_w30m_{s}s\ttk_w60m_{s}s\ttk_for_{s}s\ttk_against_{s}s");
    }
    out.push_str("\tmarket_text\n");
    for (p, r) in pairs.iter().zip(reads) {
        let h = r.h.map(|h| h - p.stamp);
        let sign = f64_from_i64(p.sign());
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            p.id,
            p.coin,
            p.kind,
            utc(p.stamp),
            r.step * 100.0,
            u8::from(r.no_print),
            u8::from(r.moved_before),
            show(h),
            show(r.h2.map(|h| h - p.stamp)),
            r.jump
                .map_or_else(|| "-".into(), |j| format!("{:+.2}", j.pct * sign)),
            r.jump.map_or_else(|| "-".into(), |j| j.prints.to_string()),
            r.jump
                .map_or_else(|| "-".into(), |j| j.prints_half.to_string()),
        );
        for left in &r.left {
            match left {
                Some(l) => {
                    for x in l.at.iter().chain([&l.for_pct, &l.against_pct]) {
                        let _ = write!(out, "\t{x:+.2}");
                    }
                    for f in l.first {
                        let _ = write!(out, "\t{}", letter(f));
                    }
                }
                None => out.push_str(&"\t-".repeat(9)),
            }
        }
        for source in [Source::OtherDays, Source::OwnJumps] {
            let v: Vec<(u64, Left)> = source.of(r, 1).into_iter().map(|l| (p.id, l)).collect();
            let (up, down, _, _) = count(&v, 0);
            if source == Source::OwnJumps {
                let _ = write!(out, "\t{}", r.own_found);
            }
            let _ = write!(out, "\t{}\t{up}\t{down}", v.len());
        }
        for got in &r.taker {
            match got {
                Some((late, l)) => {
                    let _ = write!(out, "\t{late}");
                    for x in l.at.iter().chain([&l.for_pct, &l.against_pct]) {
                        let _ = write!(out, "\t{x:+.2}");
                    }
                }
                None => out.push_str(&"\t-".repeat(7)),
            }
        }
        let _ = writeln!(out, "\t{}", p.market);
    }
    out
}

/// Count 4: blows of 5 % and live lots of the pair's coin in the windows after its stamp.
pub fn behind(
    pairs: &[Pair],
    blows: &BTreeMap<String, Vec<Blow>>,
    lots: &BTreeMap<String, Vec<i64>>,
) -> String {
    let times: BTreeMap<&str, Vec<i64>> = blows
        .iter()
        .map(|(c, v)| (c.as_str(), v.iter().map(|b| b.t).collect()))
        .collect();
    let mut out =
        String::from("kind\twindow\tpairs\tblows\tpairs_with_blow\tlots\tpairs_with_lot\n");
    for kind in KINDS {
        let mine: Vec<&Pair> = pairs.iter().filter(|p| p.kind == kind).collect();
        for (name, w) in WINDOWS {
            let got = |events: Option<&Vec<i64>>, p: &Pair| {
                events.map_or(0, |e| join::count(e, p.stamp, p.stamp + w))
            };
            let b: Vec<usize> = mine
                .iter()
                .map(|p| got(times.get(p.coin.as_str()), p))
                .collect();
            let l: Vec<usize> = mine.iter().map(|p| got(lots.get(&p.coin), p)).collect();
            let _ = writeln!(
                out,
                "{kind}\t{name}\t{}\t{}\t{}\t{}\t{}",
                mine.len(),
                b.iter().sum::<usize>(),
                b.iter().filter(|&&n| n > 0).count(),
                l.iter().sum::<usize>(),
                l.iter().filter(|&&n| n > 0).count()
            );
        }
    }
    out
}

/// The word of the page and, beside it, counts 1 and 2 by kind.
pub fn word(pairs: &[Pair], reads: &[Read]) -> String {
    let won = moved(pairs, reads, "won");
    let v: Vec<(u64, Left)> = won
        .iter()
        .filter_map(|(p, r)| r.left.get(1).copied().flatten().map(|l| (p.id, l)))
        .collect();
    let (up, down, neither, decided) = count(&v, 0);
    let n = up + down;
    let p = stat::tail(up, n, 1.0 / 3.0);
    let (bet_up, bets, tied) = stat::by_notice(&decided);
    let verdict = if n < DECIDED {
        "not read: fewer than 10 decided pairs"
    } else if up * 100 >= n * SHARE_PCT && p < P_MAX {
        "after a won notice the way goes on"
    } else {
        "the word is not met"
    };
    let all_won = pairs.iter().filter(|p| p.kind == "won").count();
    let mut out = format!(
        "{verdict}\nwon pairs {all_won}, moved 1 % within 120 s {}, from h+5s: up first {up}, down first {down}, neither {neither}; p against 1/3 {p:.4}; by notice {bet_up}/{bets} (tied {tied}) p {:.4}\n",
        won.len(),
        stat::tail(bet_up, bets, 1.0 / 3.0)
    );
    out.push_str("kind\tpairs\tno_print\tmoved_before\th_1pct\th_2pct\tmedian_h_ms\tmedian_h2_ms\tjump_with_news\tmedian_jump_pct\n");
    for kind in KINDS {
        let mine: Vec<(&Pair, &Read)> = pairs
            .iter()
            .zip(reads)
            .filter(|(p, _)| p.kind == kind)
            .collect();
        let ms = |f: &dyn Fn(&Read) -> Option<i64>| {
            let mut v: Vec<i64> = mine
                .iter()
                .filter_map(|(p, r)| f(r).map(|h| h - p.stamp))
                .collect();
            v.sort_unstable();
            show(v.get(v.len() / 2).copied())
        };
        let jumps: Vec<f64> = mine
            .iter()
            .filter_map(|(p, r)| r.jump.map(|j| j.pct * f64_from_i64(p.sign())))
            .collect();
        let _ = writeln!(
            out,
            "{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}/{}\t{}",
            mine.len(),
            mine.iter().filter(|(_, r)| r.no_print).count(),
            mine.iter().filter(|(_, r)| r.moved_before).count(),
            mine.iter().filter(|(_, r)| r.h.is_some()).count(),
            mine.iter().filter(|(_, r)| r.h2.is_some()).count(),
            ms(&|r| r.h),
            ms(&|r| r.h2),
            jumps.iter().filter(|&&x| x > 0.0).count(),
            jumps.len(),
            median(jumps.clone()),
        );
    }
    out
}
