//! Items 2, 3 and 5: the groups of the turns, the lever rows, the take at the other edge and the cells of a high share of won.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{Context, Result};

use super::books::{at_fall, book, side, Spec, Take, SIDES};
use super::turns::{
    clean, group_of, sawed, GROUPS, MAIN, SIZES, SIZE_NAMES, VARIANTS, WINDOWS, WINDOW_NAMES,
};
use super::{Read, PAGE, STANDS};
use crate::fastturn::load::Cases;
use crate::fastturn::money::{self, count, in_set, Pick, Set, Stats, SETS};
use crate::fastturn::z::Z;
use crate::fastturn::FLOOR;
use crate::riskset::money::Trade;

/// (variant, size, window) of a mark.
pub type Mark = (usize, usize, usize);

/// The turns of a lot by a mark.
pub fn turns(read: &[Read], i: usize, m: Mark) -> u32 {
    read.get(i)
        .and_then(|r| r.turns.get(m.0)?.get(m.1)?.get(m.2).copied())
        .unwrap_or(0)
}

fn delay(c: &Cases, i: usize) -> i64 {
    c.meta.get(i).map_or(i64::MAX, |m| m.delay)
}

fn keeps(c: &Cases, i: usize, pick: &Pick) -> bool {
    c.meta.get(i).is_some_and(|m| pick.keeps(m))
}

const TURN_HEAD: &str =
    "variant\tsize\twindow\tset\tside\tturns\ttrades\tusd\tusd_a_trade\twon\tminus\n";

/// Item 2: the live book (dealt once) split by the turns of its lots.
pub fn turn_groups(c: &Cases, read: &[Read]) -> String {
    let mut out = String::from(TURN_HEAD);
    let books: Vec<(Set, &str, Vec<Trade<'_>>)> = SETS
        .iter()
        .map(|&(set, name)| (set, name, money::book(c, &Pick::LIVE, set)))
        .collect();
    for (v, vname) in VARIANTS.iter().enumerate() {
        for s in 0..SIZES.len() {
            for w in 0..WINDOWS.len() {
                for (_, set_name, live) in &books {
                    for (sd, side_name) in SIDES {
                        let mine = side(live, sd);
                        for (g, group) in GROUPS.iter().enumerate() {
                            let part: Vec<Trade<'_>> = mine
                                .iter()
                                .filter(|t| {
                                    c.of(t.l)
                                        .is_some_and(|i| group_of(turns(read, i, (v, s, w))) == g)
                                })
                                .cloned()
                                .collect();
                            let st = money::stats(c, &part);
                            let _ = writeln!(
                                out,
                                "{vname}\t{}\t{}\t{set_name}\t{side_name}\t{group}\t{:.2}\t{:.1}\t{:.2}\t{:.1}\t{:.1}",
                                SIZE_NAMES.get(s).copied().unwrap_or("?"),
                                WINDOW_NAMES.get(w).copied().unwrap_or("?"),
                                st.trades,
                                st.usd,
                                st.usd / st.trades,
                                st.won,
                                st.minus
                            );
                        }
                    }
                }
            }
        }
    }
    out
}

/// The lots the book leaves out, with their turns.
pub fn broken(c: &Cases, read: &[Read]) -> String {
    let mut out = String::from("grid\tcoin\tsd\tt_in\tturns_0.5_100ms\tusd_stored\n");
    for (i, (l, m)) in c.lots.iter().zip(&c.meta).enumerate() {
        if m.broken {
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{:.3}",
                l.grid,
                l.coin,
                l.sd,
                l.t_in,
                turns(read, i, MAIN),
                l.size * l.net
            );
        }
    }
    out
}

/// The lever rows of item 3 by one mark.
pub fn levers(c: &Cases, read: &[Read], m: Mark) -> Vec<(String, Spec)> {
    let n = c.lots.len();
    let is_clean = |i: usize| clean(turns(read, i, m));
    let is_saw = |i: usize| sawed(turns(read, i, m));
    let weigh = |up: f64, down: f64| {
        Spec::sized(n, move |i| {
            if is_clean(i) {
                up
            } else if is_saw(i) {
                down
            } else {
                1.0
            }
        })
    };
    let z = Pick {
        z: Some(Z),
        ..Pick::LIVE
    };
    let y50 = Pick {
        y: Some(50),
        ..Pick::LIVE
    };
    let fast = |i: usize| delay(c, i) <= Z.0;
    let mut rows = vec![
        ("live".to_string(), Spec::live(n)),
        ("clean_only".to_string(), Spec::only(n, is_clean)),
        (
            "clean_only_y50".to_string(),
            Spec::only(n, |i| is_clean(i) && keeps(c, i, &y50)),
        ),
    ];
    for up in [1.5, 2.0, 3.0] {
        rows.push((format!("clean{up}x"), weigh(up, 1.0)));
    }
    rows.push(("saw0.5x".to_string(), weigh(1.0, 0.5)));
    for up in [1.5, 2.0, 3.0] {
        rows.push((format!("clean{up}x_saw0.5x"), weigh(up, 0.5)));
    }
    rows.push(("Z".to_string(), Spec::only(n, |i| keeps(c, i, &z))));
    for (name, up, down) in [("Z_clean2x", 2.0, 1.0), ("Z_clean2x_saw0.5x", 2.0, 0.5)] {
        let mut spec = weigh(up, down);
        spec.keep = (0..n).map(|i| keeps(c, i, &z)).collect();
        rows.push((name.to_string(), spec));
    }
    rows.push(("Zfast".to_string(), Spec::only(n, fast)));
    rows.push((
        "Zfast_clean".to_string(),
        Spec::only(n, |i| fast(i) && is_clean(i)),
    ));
    rows.push((
        "Zfast_not_clean".to_string(),
        Spec::only(n, |i| fast(i) && !is_clean(i)),
    ));
    rows
}

pub const ROW_HEAD: &str = "set\tside\trow\tusd\tfall\tminus\ttrades\twon\tusd_a_trade\tfall_factor\tusd_at_fall\tfall_got\ttrades_at_fall\tmonths\n";

/// One row against live at live's fall: the numbers of each side of the book dealt once.
fn row_lines(
    out: &mut String,
    c: &Cases,
    read: &[Read],
    name: &str,
    spec: &Spec,
    live_fall: &BTreeMap<usize, f64>,
) {
    for (k, &(set, set_name)) in SETS.iter().enumerate() {
        let v = book(c, read, set, spec, 1.0);
        let target = live_fall.get(&k).copied().unwrap_or(f64::NAN);
        let (factor, at) = at_fall(c, read, set, spec, target);
        let scaled = book(c, read, set, spec, factor);
        for (sd, side_name) in SIDES {
            let s = money::stats(c, &side(&v, sd));
            let f = money::stats(c, &side(&scaled, sd));
            let months: Vec<String> = s
                .months
                .iter()
                .map(|(m, v)| format!("{}-{:02}:{v:.1}", m / 100, m % 100))
                .collect();
            let _ = writeln!(
                out,
                "{set_name}\t{side_name}\t{name}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.2}\t{factor:.3}\t{:.1}\t{:.1}\t{:.2}\t{}",
                s.usd,
                s.fall,
                s.minus,
                s.trades,
                s.won,
                s.usd / s.trades,
                f.usd,
                if sd == 0 { at.fall } else { f.fall },
                f.trades,
                months.join(",")
            );
        }
    }
}

/// Live's largest fall by set (0 = fine step, 1 = every contract).
pub fn live_falls(c: &Cases) -> BTreeMap<usize, f64> {
    SETS.iter()
        .enumerate()
        .map(|(k, &(set, _))| (k, money::stats(c, &money::book(c, &Pick::LIVE, set)).fall))
        .collect()
}

/// A table of rows.
pub fn rows(c: &Cases, read: &[Read], list: &[(String, Spec)]) -> String {
    let falls = live_falls(c);
    let mut out = String::from(ROW_HEAD);
    for (name, spec) in list {
        row_lines(&mut out, c, read, name, spec, &falls);
    }
    out
}

/// The named lever (2x clean, 0.5x sawed) and clean alone by every variant, size and window.
pub fn lever_marks(c: &Cases, read: &[Read]) -> String {
    let mut list = Vec::new();
    for (v, vname) in VARIANTS.iter().enumerate() {
        for s in 0..SIZES.len() {
            for w in 0..WINDOWS.len() {
                let tag = format!(
                    "{vname}|{}|{}",
                    SIZE_NAMES.get(s).copied().unwrap_or("?"),
                    WINDOW_NAMES.get(w).copied().unwrap_or("?")
                );
                for (name, mut spec) in levers(c, read, (v, s, w)) {
                    if name == "clean_only" || name == "clean2x_saw0.5x" {
                        if v == 1 {
                            // on an 8 ms line the lots filled within 4 ms of the arrival are gone as well
                            spec.keep = (0..c.lots.len())
                                .map(|i| {
                                    spec.keep.get(i) == Some(&true)
                                        && c.meta.get(i).is_some_and(|m| m.wait >= FLOOR)
                                })
                                .collect();
                        }
                        list.push((format!("{name}|{tag}"), spec));
                    }
                }
            }
        }
    }
    let mut floor = Spec::live(c.lots.len());
    floor.keep = (0..c.lots.len())
        .map(|i| c.meta.get(i).is_some_and(|m| m.wait >= FLOOR))
        .collect();
    list.push(("live|8ms_floor".to_string(), floor));
    rows(c, read, &list)
}

/// The lots a take is put on.
pub const ON: [&str; 3] = ["sawed", "clean", "all"];

fn on(read: &[Read], i: usize, which: usize) -> bool {
    let n = turns(read, i, MAIN);
    match which {
        0 => sawed(n),
        1 => clean(n),
        _ => true,
    }
}

/// A take row's spec.
pub fn take_spec(c: &Cases, read: &[Read], take: Take, which: usize) -> Spec {
    let n = c.lots.len();
    let mut spec = Spec::live(n);
    spec.take = (0..n).map(|i| on(read, i, which).then_some(take)).collect();
    spec
}

pub const LEVEL_NAMES: [&str; 2] = ["edge", "half_way"];

/// Item 5: live, then the take by level, share, stand and lots.
pub fn takes(c: &Cases, read: &[Read]) -> Vec<(String, Spec)> {
    let mut list = vec![("live".to_string(), Spec::live(c.lots.len()))];
    for (which, on_name) in ON.iter().enumerate() {
        for (level, level_name) in LEVEL_NAMES.iter().enumerate() {
            for share in [1.0, 0.5] {
                for (stand, at) in STANDS.iter().enumerate() {
                    let take = Take {
                        level,
                        stand,
                        share,
                    };
                    list.push((
                        format!("take|{on_name}|{level_name}|share{share}|fill+{at}ms"),
                        take_spec(c, read, take, which),
                    ));
                }
            }
        }
    }
    // an 8 ms line: the lots filled within 4 ms of the arrival are gone, sawed by the turns known 4 ms earlier
    let fast = |spec: &mut Spec| {
        spec.keep = (0..c.lots.len())
            .map(|i| c.meta.get(i).is_some_and(|m| m.wait >= FLOOR))
            .collect();
    };
    let mut floor = Spec::live(c.lots.len());
    fast(&mut floor);
    list.push(("floor8|live".to_string(), floor));
    for (level, level_name) in LEVEL_NAMES.iter().enumerate() {
        for (stand, at) in [(0, 4), (PAGE, 8), (4, 16)] {
            let take = Take {
                level,
                stand,
                share: 1.0,
            };
            let mut spec = Spec::live(c.lots.len());
            spec.take = (0..c.lots.len())
                .map(|i| sawed(turns(read, i, (1, MAIN.1, MAIN.2))).then_some(take))
                .collect();
            fast(&mut spec);
            list.push((
                format!("floor8|take|sawed|{level_name}|share1|fill+{at}ms"),
                spec,
            ));
        }
    }
    list
}

/// How often the level is reached before the exit, and what live made of the lots that reach it and the others.
pub fn reach(c: &Cases, read: &[Read]) -> String {
    let mut out = String::from(
        "set\tside\tlots_of\tlevel\tfill_plus_ms\tlots\tno_level\tlevel_pct_med\treached_pct\tfull_pct\tusd_reached\tusd_not\tstop_pct_not\n",
    );
    for &(set, set_name) in &SETS {
        for (sd, side_name) in SIDES {
            for (which, on_name) in ON.iter().enumerate() {
                for (level, level_name) in LEVEL_NAMES.iter().enumerate() {
                    for (stand, at) in [(0, 4), (1, 8)] {
                        let lots: Vec<usize> = (0..c.lots.len())
                            .filter(|&i| {
                                in_set(c, i, set)
                                    && on(read, i, which)
                                    && c.lots.get(i).is_some_and(|l| sd == 0 || l.sd == sd)
                            })
                            .collect();
                        let (mut none, mut reached, mut full, mut stopped, mut not) =
                            (0, 0, 0, 0, 0);
                        let (mut usd_in, mut usd_out) = (0.0, 0.0);
                        let mut away = Vec::new();
                        for &i in &lots {
                            let (Some(l), Some(r), Some(m)) =
                                (c.lots.get(i), read.get(i), c.meta.get(i))
                            else {
                                continue;
                            };
                            let Some(x) = r.levels.get(level).and_then(|x| x.as_ref()) else {
                                none += 1;
                                continue;
                            };
                            away.push((x.price / l.p_in - 1.0).abs() * 100.0);
                            let got: f64 = x
                                .quals
                                .get(stand)
                                .map_or(0.0, |q| q.iter().map(|q| q.1).sum());
                            if got > 0.0 {
                                reached += 1;
                                full += u32::from(got >= l.size / l.p_in * 0.999);
                                usd_in += l.size * l.net;
                            } else {
                                not += 1;
                                stopped += u32::from(m.how == 4);
                                usd_out += l.size * l.net;
                            }
                        }
                        away.sort_by(f64::total_cmp);
                        let with = count(lots.len()) - f64::from(none);
                        let _ = writeln!(
                            out,
                            "{set_name}\t{side_name}\t{on_name}\t{level_name}\t{at}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
                            count(lots.len()) / 4.0,
                            f64::from(none) / 4.0,
                            away.get(away.len() / 2).copied().unwrap_or(f64::NAN),
                            100.0 * f64::from(reached) / with,
                            100.0 * f64::from(full) / with,
                            usd_in / 4.0,
                            usd_out / 4.0,
                            100.0 * f64::from(stopped) / f64::from(not),
                        );
                    }
                }
            }
        }
    }
    out
}

/// The share of won: turns x the order's life x the bounce x the exit.
const LIVES: [Option<i64>; 6] = [None, Some(10), Some(50), Some(100), Some(250), Some(1000)];
const EXITS: [(&str, Option<(usize, f64)>); 5] = [
    ("live", None),
    ("edge_whole", Some((0, 1.0))),
    ("edge_half", Some((0, 0.5))),
    ("halfway_whole", Some((1, 1.0))),
    ("halfway_half", Some((1, 0.5))),
];

/// A cell: (trades a grid, won, $, fall) by (set, turns, life, bounce, exit).
pub type Cells = BTreeMap<String, [f64; 4]>;

pub fn cells(c: &Cases, read: &[Read]) -> Cells {
    let n = c.lots.len();
    let mut out = Cells::new();
    for &(set, set_name) in &SETS {
        for g in 0..=GROUPS.len() {
            let group = GROUPS.get(g.wrapping_sub(1)).copied().unwrap_or("any");
            for life in LIVES {
                for fast in [false, true] {
                    let pick = Pick {
                        y: life,
                        ..Pick::LIVE
                    };
                    let keep: Vec<bool> = (0..n)
                        .map(|i| {
                            (g == 0 || group_of(turns(read, i, MAIN)) == g - 1)
                                && keeps(c, i, &pick)
                                && (!fast || delay(c, i) <= Z.0)
                        })
                        .collect();
                    // every take at the page's stand, and beside it on a faster line
                    for ((exit, take), (stand, tag)) in EXITS
                        .into_iter()
                        .flat_map(|e| [(e, (PAGE, "")), (e, (0, "@4ms"))])
                        .filter(|((_, t), (s, _))| t.is_some() || *s == PAGE)
                    {
                        let mut spec = Spec::live(n);
                        spec.keep.clone_from(&keep);
                        spec.take = vec![
                            take.map(|(level, share)| Take {
                                level,
                                stand,
                                share,
                            });
                            n
                        ];
                        let s: Stats = money::stats(c, &book(c, read, set, &spec, 1.0));
                        let key = format!(
                            "{set_name}\t{group}\t{}\t{}\t{exit}{tag}",
                            life.map_or("none".to_string(), |v| v.to_string()),
                            if fast { "fast10" } else { "any" }
                        );
                        out.insert(key, [s.trades, s.won, s.usd, s.fall]);
                    }
                }
            }
        }
    }
    out
}

const CELL_HEAD: &str = "set\tturns\tlife_ms\tbounce\texit\ttrades\twon\tusd\tfall\n";

pub fn cells_text(x: &Cells) -> String {
    let mut out = String::from(CELL_HEAD);
    for (k, [t, w, u, f]) in x {
        let _ = writeln!(out, "{k}\t{t:.2}\t{w:.1}\t{u:.1}\t{f:.1}");
    }
    out
}

pub fn cells_read(text: &str) -> Result<Cells> {
    let mut out = Cells::new();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let [set, turns, life, bounce, exit, trades, won, usd, fall] = f.as_slice() else {
            anyhow::bail!("a cell line of {} fields", f.len());
        };
        let num = |x: &str| x.parse::<f64>().with_context(|| format!("cell {line}"));
        out.insert(
            format!("{set}\t{turns}\t{life}\t{bounce}\t{exit}"),
            [num(trades)?, num(won)?, num(usd)?, num(fall)?],
        );
    }
    Ok(out)
}

/// Under this many trades a grid on a range a cell's share of won is not read.
const MIN_TRADES: f64 = 10.0;

/// The cells of 70 % won and more on both ranges (the first = the seen days), 80 % marked.
pub fn won(seen: &Cells, new: &Cells) -> String {
    let mut out = String::from(
        "set\tturns\tlife_ms\tbounce\texit\tseen_trades\tseen_won\tseen_usd\tseen_fall\tnew_trades\tnew_won\tnew_usd\tnew_fall\tboth80\n",
    );
    let mut list: Vec<(&String, [f64; 4], [f64; 4])> = seen
        .iter()
        .filter_map(|(k, &a)| new.get(k).map(|&b| (k, a, b)))
        .filter(|(_, a, b)| {
            a[0] >= MIN_TRADES && b[0] >= MIN_TRADES && a[1] >= 70.0 && b[1] >= 70.0
        })
        .collect();
    list.sort_by(|x, y| (y.2[2] + y.1[2]).total_cmp(&(x.2[2] + x.1[2])));
    for (k, a, b) in list {
        let _ = writeln!(
            out,
            "{k}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{}",
            a[0],
            a[1],
            a[2],
            a[3],
            b[0],
            b[1],
            b[2],
            b[3],
            u8::from(a[1] >= 80.0 && b[1] >= 80.0)
        );
    }
    out
}
