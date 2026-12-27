//! The page's tables 1 - 6 and the numbers its reading rule asks for.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};

use super::data::SPOT;
use super::funding;
use super::marks::{CoinDay, Marked, Marks, Stick, Study, AHEAD};
use super::stats::{at, band, share, Band, Items, Of};
use crate::fastturn::load::Cases;

const R_USD: f64 = 5.0;
const GRIDS: f64 = 4.0;
const STILL: f64 = 0.10;
const COINS: [&str; 4] = ["SIRENUSDT", "RAVEUSDT", "POWERUSDT", "IRYSUSDT"];

pub const RANGES: [(&str, Option<usize>); 3] =
    [("feb-jul", Some(0)), ("oct-dec", Some(1)), ("both", None)];
pub const SIDES: [(&str, i8); 2] = [("fall", 1), ("rise", -1)];
pub const LISTS: [(&str, Option<bool>); 3] = [
    ("all", None),
    ("list", Some(true)),
    ("outside", Some(false)),
];

type Keep = fn(&Marks) -> bool;

fn beyond4(m: &Marks) -> bool {
    m.b4.is_some_and(|b| b.beyond)
}
fn inside4(m: &Marks) -> bool {
    m.b4.is_some_and(|b| !b.beyond)
}

const SPLITS: [(&str, Keep); 9] = [
    ("all", |_| true),
    ("beyond_4h", beyond4),
    ("inside_4h", inside4),
    ("beyond_24h", |m| m.b24.is_some_and(|b| b.beyond)),
    ("inside_24h", |m| m.b24.is_some_and(|b| !b.beyond)),
    ("range_0_5", |m| m.r4.is_some_and(|r| r < 0.05)),
    ("range_5_10", |m| {
        m.r4.is_some_and(|r| (0.05..0.10).contains(&r))
    }),
    ("range_10_20", |m| {
        m.r4.is_some_and(|r| (0.10..0.20).contains(&r))
    }),
    ("range_20_up", |m| m.r4.is_some_and(|r| r >= 0.20)),
];
const BREAKS: [(&str, Keep); 3] = [
    ("all", |_| true),
    ("beyond_4h", beyond4),
    ("inside_4h", inside4),
];

/// Coin-days numbered once over sticks and lots.
struct Ids(HashMap<(String, i64), usize>);

impl Ids {
    fn of(&mut self, sym: &str, t: i64) -> usize {
        let n = self.0.len();
        *self
            .0
            .entry((sym.to_string(), t.div_euclid(86_400_000)))
            .or_insert(n)
    }
}

pub struct S<'a> {
    day: usize,
    x: &'a Stick,
}

pub struct L<'a> {
    pub day: usize,
    pub x: &'a Marked,
}

pub struct All<'a> {
    sticks: Vec<S<'a>>,
    lots: Vec<L<'a>>,
    cells: Cell<usize>,
    pub days: &'a [CoinDay],
}

impl<'a> All<'a> {
    pub fn sticks(&self, keep: impl Fn(&Stick) -> bool) -> Vec<&S<'a>> {
        self.sticks.iter().filter(|s| keep(s.x)).collect()
    }
    pub fn lots(&self, keep: impl Fn(&Marked) -> bool) -> Vec<&L<'a>> {
        self.lots.iter().filter(|l| keep(l.x)).collect()
    }
    pub fn band(&self, a: &[(usize, f64)], b: Option<&[(usize, f64)]>, of: Of) -> Band {
        self.cells.set(self.cells.get() + 1);
        band(a, b, of)
    }
}

pub fn of_stick(v: &[&S<'_>], f: impl Fn(&Stick) -> Option<f64>) -> Items {
    v.iter().filter_map(|s| Some((s.day, f(s.x)?))).collect()
}

pub fn r_of(v: &[&L<'_>]) -> Items {
    v.iter().map(|l| (l.day, l.x.lot.pnl / R_USD)).collect()
}

pub fn usd(v: &[&L<'_>]) -> f64 {
    v.iter().map(|l| l.x.lot.pnl).sum::<f64>() / GRIDS
}

pub fn num(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.3}")
    } else {
        String::new()
    }
}

pub fn banded(b: Band) -> String {
    format!("{}\t{}\t{}", num(b.v), num(b.lo), num(b.hi))
}

/// lots, R a lot with its band, $
fn lots_cell(all: &All<'_>, v: &[&L<'_>]) -> String {
    let b = all.band(&r_of(v), None, Of::Mean);
    format!("{}\t{}\t{:.1}", v.len(), banded(b), usd(v))
}

pub fn side_of_range(range: Option<usize>, sd: i8) -> impl Fn(usize, i8) -> bool {
    move |r, s| range.is_none_or(|x| x == r) && s == sd
}

fn coin_days(v: &[&S<'_>]) -> usize {
    let mut d: Vec<usize> = v.iter().map(|s| s.day).collect();
    d.sort_unstable();
    d.dedup();
    d.len()
}

/// Tables 1 and 2: the price after the stick and the open interest over it.
fn price_and_position(all: &All<'_>) -> (String, String) {
    let mut t1 = String::from("range\tside\tlist\tsplit\tsticks\tcoin_days");
    for h in AHEAD {
        let _ = write!(t1, "\tg{h}_med\tg{h}_q25\tg{h}_q75");
    }
    t1.push_str("\tg60_lo\tg60_hi\tpast_tip\texcess_med_pct\tshare_of_stick_med\n");
    let mut t2 = String::from(
        "range\tside\tlist\tsplit\tsticks\toi_known\thold_med_pct\thold_up\thold_up_lo\thold_up_hi\thold_down\tn15\tmed15_pct\tup15\tn60\tmed60_pct\tup60\n",
    );
    for (range, r) in RANGES {
        for (side, sd) in SIDES {
            let here = side_of_range(r, sd);
            for (list, l) in LISTS {
                for (split, keep) in SPLITS {
                    let v = all.sticks(|s| {
                        here(s.range, s.sd) && l.is_none_or(|x| x == s.listed) && keep(&s.marks)
                    });
                    let head = format!("{range}\t{side}\t{list}\t{split}\t{}", v.len());
                    let _ = write!(t1, "{head}\t{}", coin_days(&v));
                    for (k, _) in AHEAD.iter().enumerate() {
                        let g = of_stick(&v, |s| s.given.get(k).copied().flatten());
                        let _ = write!(
                            t1,
                            "\t{}\t{}\t{}",
                            num(at(&g, 500)),
                            num(at(&g, 250)),
                            num(at(&g, 750))
                        );
                    }
                    let g60 = of_stick(&v, |s| s.given.get(3).copied().flatten());
                    let b = all.band(&g60, None, Of::Median);
                    let past = of_stick(&v, |s| s.past_tip.map(|p| f64::from(u8::from(p))));
                    let over = |f: fn(&super::marks::Break) -> Option<f64>| {
                        of_stick(&v, |s| s.marks.b4.filter(|b| b.beyond).and_then(|b| f(&b)))
                    };
                    let _ = writeln!(
                        t1,
                        "\t{}\t{}\t{}\t{}\t{}",
                        num(b.lo),
                        num(b.hi),
                        num(share(&past, |x| x > 0.5)),
                        num(at(&over(|b| Some(b.excess * 100.0)), 500)),
                        num(at(&over(|b| b.share), 500))
                    );
                    let hold = of_stick(&v, |s| s.marks.oi_hold);
                    let up = |x: &[(usize, f64)]| -> Items {
                        x.iter()
                            .map(|&(d, v)| (d, f64::from(u8::from(v > 0.0))))
                            .collect()
                    };
                    let ub = all.band(&up(&hold), None, Of::Mean);
                    let _ = write!(
                        t2,
                        "{head}\t{}\t{}\t{}\t{}",
                        hold.len(),
                        num(at(&hold, 500)),
                        banded(ub),
                        num(share(&hold, |x| x < 0.0))
                    );
                    let n15 = of_stick(&v, |s| s.marks.oi_next15);
                    let n60 = of_stick(&v, |s| s.marks.oi_next60);
                    for x in [n15, n60] {
                        let _ = write!(
                            t2,
                            "\t{}\t{}\t{}",
                            x.len(),
                            num(at(&x, 500)),
                            num(share(&x, |v| v > 0.0))
                        );
                    }
                    t2.push('\n');
                }
            }
        }
    }
    (t1, t2)
}

/// sticks, the share given back at 60 (with its band) and 240 minutes, then the filled lots of the side
fn within(all: &All<'_>, v: &[&S<'_>], lots: &[&L<'_>]) -> String {
    let g60 = of_stick(v, |s| s.given.get(3).copied().flatten());
    let g240 = of_stick(v, |s| s.given.get(4).copied().flatten());
    format!(
        "{}\t{}\t{}\t{}",
        v.len(),
        banded(all.band(&g60, None, Of::Median)),
        num(at(&g240, 500)),
        lots_cell(all, lots)
    )
}

const WITHIN_HEAD: &str = "sticks\tg60_med\tg60_lo\tg60_hi\tg240_med\tlots\tr\tr_lo\tr_hi\tusd";

const OI: [(&str, Keep); 2] = [
    ("fell", |m| m.oi_hold.is_some_and(|x| x < 0.0)),
    ("rose", |m| m.oi_hold.is_some_and(|x| x > 0.0)),
];
const STILLS: [(&str, Keep); 2] = [
    ("still", |m| m.r4.is_some_and(|r| r < STILL)),
    ("not_still", |m| m.r4.is_some_and(|r| r >= STILL)),
];

/// Table 3 (the mark against mere side) and the 2 x 2 of still and breakout.
fn mark_within_side(all: &All<'_>) -> (String, String) {
    let mut t3 = format!("range\tside\tlist\tbreak\toi\t{WITHIN_HEAD}\n");
    let mut t3b = format!("range\tside\tlist\tstill\tbreak\t{WITHIN_HEAD}\n");
    for (range, r) in RANGES {
        for (side, sd) in SIDES {
            let here = side_of_range(r, sd);
            for (list, l) in LISTS {
                let pair = |keep: &dyn Fn(&Marks) -> bool| {
                    let v = all.sticks(|s| {
                        here(s.range, s.sd) && l.is_none_or(|x| x == s.listed) && keep(&s.marks)
                    });
                    let lots = all.lots(|x| {
                        here(x.range, x.lot.sd)
                            && l.is_none_or(|y| y == x.lot.listed)
                            && keep(&x.marks)
                    });
                    within(all, &v, &lots)
                };
                for (brk, b) in BREAKS {
                    for (oi, o) in OI {
                        let cell = pair(&|m| b(m) && o(m));
                        let _ = writeln!(t3, "{range}\t{side}\t{list}\t{brk}\t{oi}\t{cell}");
                    }
                }
                for (still, q) in STILLS {
                    for (brk, b) in BREAKS.iter().skip(1) {
                        let cell = pair(&|m| q(m) && b(m));
                        let _ = writeln!(t3b, "{range}\t{side}\t{list}\t{still}\t{brk}\t{cell}");
                    }
                }
            }
        }
    }
    (t3, t3b)
}

/// Table 4: spot classes.
fn spot_table(all: &All<'_>) -> String {
    let mut t4 = format!("range\tspot\tside\tbreak\t{WITHIN_HEAD}\n");
    for (range, r) in RANGES {
        for (k, name) in SPOT.iter().enumerate() {
            for (side, sd) in SIDES {
                let here = side_of_range(r, sd);
                for (brk, b) in BREAKS {
                    let v = all.sticks(|s| here(s.range, s.sd) && s.spot == k && b(&s.marks));
                    let lots = all.lots(|x| here(x.range, x.lot.sd) && x.spot == k && b(&x.marks));
                    let cell = within(all, &v, &lots);
                    let _ = writeln!(t4, "{range}\t{name}\t{side}\t{brk}\t{cell}");
                }
            }
        }
    }
    t4
}

type Group = fn(&Marked) -> bool;

const SEND: [(&str, Group); 11] = [
    ("all", |_| true),
    ("send_beyond", |x| x.send_beyond == Some(true)),
    ("send_inside", |x| x.send_beyond == Some(false)),
    ("oi4h_up", |x| x.marks.oi_prev4.is_some_and(|v| v > 0.0)),
    ("oi4h_down", |x| x.marks.oi_prev4.is_some_and(|v| v < 0.0)),
    ("oi24h_up", |x| x.marks.oi_prev24.is_some_and(|v| v > 0.0)),
    ("oi24h_down", |x| x.marks.oi_prev24.is_some_and(|v| v < 0.0)),
    ("funding_below_0", |x| x.marks.fund.is_some_and(|v| v < 0.0)),
    ("funding_above_0", |x| x.marks.fund.is_some_and(|v| v > 0.0)),
    ("still", |x| x.marks.r4.is_some_and(|r| r < STILL)),
    ("not_still", |x| x.marks.r4.is_some_and(|r| r >= STILL)),
];

/// Table 5: what is known before the send, and the two books with the shorts beyond the range refused.
fn before_send(all: &All<'_>) -> (String, String) {
    let mut t5 = String::from("range\tlist\tgroup\tside\tlots\tr\tr_lo\tr_hi\tusd\n");
    let mut books =
        String::from("range\tbook\tshorts\tlots\tshorts_lots\tsum_r_a_grid\tr_a_lot\tusd\n");
    let sides = [("long", 1i8), ("short", -1)];
    for (range, r) in RANGES {
        for (list, l) in LISTS {
            for (group, keep) in SEND {
                for (side, sd) in sides {
                    let here = side_of_range(r, sd);
                    let v = all.lots(|x| {
                        here(x.range, x.lot.sd) && l.is_none_or(|y| y == x.lot.listed) && keep(x)
                    });
                    let cell = lots_cell(all, &v);
                    let _ = writeln!(t5, "{range}\t{list}\t{group}\t{side}\t{cell}");
                }
            }
        }
        for (book, outside) in [("live", false), ("assembly", true)] {
            for (name, only_inside) in [("all", false), ("inside_at_send", true)] {
                let v = all.lots(|x| {
                    let lot = &x.lot;
                    let taken = lot.listed
                        || (outside && lot.sd > 0 && x.marks.r4.is_some_and(|q| q < STILL));
                    let short = !only_inside || lot.sd > 0 || x.send_beyond == Some(false);
                    r.is_none_or(|y| y == x.range) && taken && short
                });
                let total: f64 = v.iter().map(|l| l.x.lot.pnl / R_USD).sum();
                let _ = writeln!(
                    books,
                    "{range}\t{book}\t{name}\t{}\t{}\t{:.1}\t{}\t{:.1}",
                    v.len(),
                    v.iter().filter(|l| l.x.lot.sd < 0).count(),
                    total / GRIDS,
                    num(total / f64_from_usize(v.len())),
                    usd(&v)
                );
            }
        }
    }
    (t5, books)
}

type Mark = fn(&Marks) -> Option<bool>;

fn fuel(m: &Marks) -> bool {
    [a1(m), a2(m), a3(m)].contains(&Some(true))
}
fn way(m: &Marks) -> bool {
    [b1(m), b2(m), b3(m), b4(m)].contains(&Some(true))
}
fn a1(m: &Marks) -> Option<bool> {
    m.fund.map(|x| x <= -0.1)
}
fn a2(m: &Marks) -> Option<bool> {
    m.fund24.map(|x| x <= -0.3)
}
fn a3(m: &Marks) -> Option<bool> {
    Some(m.oi_prev24? > 0.0 && m.p24? > 0.0)
}
fn a4(m: &Marks) -> Option<bool> {
    Some(m.oi_prev24? > 0.0 && m.p24? < 0.0)
}
fn b1(m: &Marks) -> Option<bool> {
    m.p24.map(|x| x > 0.20)
}
fn b2(m: &Marks) -> Option<bool> {
    m.p3d.map(|x| x > 0.50)
}
fn b3(m: &Marks) -> Option<bool> {
    Some(m.s24? >= 0.3 && m.p24? > 0.10)
}
fn b4(m: &Marks) -> Option<bool> {
    Some(m.s3d? >= 0.3 && m.p3d? > 0.20)
}
fn kept(m: &Marks) -> bool {
    m.kept == Some(true)
}

const MARKS: [(&str, Mark); 15] = [
    ("a_funding_now", a1),
    ("a_funding_24h", a2),
    ("a_oi_up_price_up", a3),
    ("a_oi_up_price_down", a4),
    ("b_day_up_20", b1),
    ("b_3d_up_50", b2),
    ("b_day_straight", b3),
    ("b_3d_straight", b4),
    ("c_last_kept", |m| Some(kept(m))),
    ("c_kept_and_a", |m| Some(kept(m) && fuel(m))),
    ("c_kept_and_b", |m| Some(kept(m) && way(m))),
    ("d_streak_0", |m| Some(m.streak == 0)),
    ("d_streak_1", |m| Some(m.streak == 1)),
    ("d_streak_2", |m| Some(m.streak == 2)),
    ("d_streak_3_up", |m| Some(m.streak >= 3)),
];

/// Table 6: the coin that climbs.
fn climbing(all: &All<'_>) -> String {
    let mut t6 = String::from(
        "range\tlist\tmark\tside\tlots\tr\tr_lo\tr_hi\tusd\tnot_lots\tnot_r\tnot_r_lo\tnot_r_hi\tnot_usd\tusd_without_siren",
    );
    for c in COINS {
        let _ = write!(t6, "\t{c}");
    }
    t6.push('\n');
    for (range, r) in RANGES {
        for (list, l) in LISTS {
            for (name, mark) in MARKS {
                for (side, sd) in [("long", 1i8), ("short", -1)] {
                    let here = side_of_range(r, sd);
                    let pick = |want: bool| {
                        all.lots(|x| {
                            here(x.range, x.lot.sd)
                                && l.is_none_or(|y| y == x.lot.listed)
                                && mark(&x.marks) == Some(want)
                        })
                    };
                    let (yes, no) = (pick(true), pick(false));
                    let rest: Vec<&L<'_>> = yes
                        .iter()
                        .copied()
                        .filter(|x| x.x.lot.sym != "SIRENUSDT")
                        .collect();
                    let _ = write!(
                        t6,
                        "{range}\t{list}\t{name}\t{side}\t{}\t{}\t{:.1}",
                        lots_cell(all, &yes),
                        lots_cell(all, &no),
                        usd(&rest)
                    );
                    for c in COINS {
                        let one: Vec<&L<'_>> =
                            yes.iter().copied().filter(|x| x.x.lot.sym == c).collect();
                        let _ = write!(t6, "\t{:.1}", usd(&one));
                    }
                    t6.push('\n');
                }
            }
        }
    }
    t6
}

/// The numbers the page's reading rule names.
fn reading(all: &All<'_>) -> String {
    let mut out = String::from("rule\trange\twhat\tn_a\tn_b\tv\tlo\thi\n");
    let g60 = |range: Option<usize>, sd: i8, keep: &dyn Fn(&Stick) -> bool| {
        let v = all.sticks(|s| range.is_none_or(|x| x == s.range) && s.sd == sd && keep(s));
        of_stick(&v, |s| s.given.get(3).copied().flatten())
    };
    let mut row = |rule: &str, range: &str, what: &str, a: usize, b: usize, x: Band| {
        let _ = writeln!(out, "{rule}\t{range}\t{what}\t{a}\t{b}\t{}", banded(x));
    };
    for (range, r) in RANGES {
        // R1: falls beyond the range less rises beyond it
        let (f, u) = (
            g60(r, 1, &|s| beyond4(&s.marks)),
            g60(r, -1, &|s| beyond4(&s.marks)),
        );
        let d = all.band(&f, Some(&u), Of::Median);
        row(
            "R1",
            range,
            "g60 falls less rises, beyond",
            f.len(),
            u.len(),
            d,
        );
        // R2: the share of open interest up over a rise, down over a fall
        for (what, sd, up) in [
            ("rises beyond: oi up", -1i8, true),
            ("falls beyond: oi down", 1, false),
        ] {
            let v =
                all.sticks(|s| r.is_none_or(|x| x == s.range) && s.sd == sd && beyond4(&s.marks));
            let x = of_stick(&v, |s| {
                s.marks
                    .oi_hold
                    .map(|c| f64::from(u8::from(if up { c > 0.0 } else { c < 0.0 })))
            });
            let b = all.band(&x, None, Of::Mean);
            row("R2", range, what, x.len(), 0, b);
        }
        // R3: R where open interest fell less where it rose
        for (side, sd) in [("longs", 1i8), ("shorts", -1)] {
            for (brk, keep) in BREAKS {
                let pick = |o: Keep| {
                    r_of(&all.lots(|x| {
                        r.is_none_or(|y| y == x.range)
                            && x.lot.sd == sd
                            && keep(&x.marks)
                            && o(&x.marks)
                    }))
                };
                let (fell, rose) = (pick(OI[0].1), pick(OI[1].1));
                let d = all.band(&fell, Some(&rose), Of::Mean);
                let what = format!("{side}, {brk}: R oi fell less rose");
                row("R3", range, &what, fell.len(), rose.len(), d);
            }
        }
        // R4: D of R1 by spot class
        for (k, name) in SPOT.iter().enumerate() {
            let (f, u) = (
                g60(r, 1, &|s| s.spot == k && beyond4(&s.marks)),
                g60(r, -1, &|s| s.spot == k && beyond4(&s.marks)),
            );
            let d = all.band(&f, Some(&u), Of::Median);
            let what = format!("spot {name}: g60 falls less rises, beyond");
            row("R4", range, &what, f.len(), u.len(), d);
        }
        // R5: inside the range
        for (side, sd) in SIDES {
            let x = g60(r, sd, &|s| inside4(&s.marks));
            let d = all.band(&x, None, Of::Median);
            let what = format!("{side} inside: g60 median");
            row("R5", range, &what, x.len(), 0, d);
        }
    }
    out
}

/// R6: the $ of the shorts each mark refuses, without SIRENUSDT, range by range.
fn refused(all: &All<'_>) -> String {
    let mut out = String::from("mark\tfeb_lots\tfeb_usd\toct_lots\toct_usd\tworth_a_row\n");
    for (name, mark) in MARKS {
        let of = |range: usize| {
            all.lots(|x| {
                x.range == range
                    && x.lot.sd < 0
                    && x.lot.sym != "SIRENUSDT"
                    && mark(&x.marks) == Some(true)
            })
        };
        let (f, o) = (of(0), of(1));
        let worth = usd(&f) < 0.0 && usd(&o) < 0.0;
        let _ = writeln!(
            out,
            "{name}\t{}\t{:.1}\t{}\t{:.1}\t{}",
            f.len(),
            usd(&f),
            o.len(),
            usd(&o),
            if worth { "yes" } else { "no" }
        );
    }
    out
}

fn sticks_file(all: &All<'_>) -> String {
    let mut out = String::from(
        "sym\tt_ms\tsd\trange\tlisted\tspot\tref\ttip\tr4\tbeyond4\tbeyond24\toi_hold\toi15\toi60\tg1\tg5\tg15\tg60\tg240\tpast_tip\n",
    );
    let opt = |x: Option<f64>| x.map_or_else(String::new, |v| format!("{v:.4}"));
    for s in &all.sticks {
        let (x, m) = (s.x, &s.x.marks);
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            x.sym,
            x.t,
            x.sd,
            x.range,
            u8::from(x.listed),
            SPOT.get(x.spot).copied().unwrap_or(""),
            x.ref_price,
            x.tip,
            opt(m.r4),
            opt(m.b4.map(|b| b.excess)),
            opt(m.b24.map(|b| b.excess)),
            opt(m.oi_hold),
            opt(m.oi_next15),
            opt(m.oi_next60),
        );
        for g in x.given {
            let _ = write!(out, "\t{}", opt(g));
        }
        let _ = writeln!(out, "\t{}", opt(x.past_tip.map(|p| f64::from(u8::from(p)))));
    }
    out
}

fn counts(study: &Study, all: &All<'_>) -> String {
    let mut out = String::from("what\tfeb_jul\toct_dec\n");
    let c = &study.counts;
    let mut row = |name: &str, f: &dyn Fn(usize) -> usize| {
        let _ = writeln!(out, "{name}\t{}\t{}", f(0), f(1));
    };
    let get = |r: usize, f: fn(&super::marks::Counts) -> usize| c.get(r).map_or(0, f);
    row("list rows", &|r| get(r, |c| c.rows));
    row("rows of a coin with no minute bars", &|r| {
        get(r, |c| c.no_bars)
    });
    row("rows under 5 %", &|r| get(r, |c| c.small));
    row("rows of the same stick", &|r| get(r, |c| c.same));
    row("sticks", &|r| all.sticks(|s| s.range == r).len());
    row("sticks, no tick of the day", &|r| get(r, |c| c.no_step));
    row("sticks, open interest over it unknown", &|r| {
        all.sticks(|s| s.range == r && s.marks.oi_hold.is_none())
            .len()
    });
    row("sticks, funding unknown", &|r| {
        all.sticks(|s| s.range == r && s.marks.fund.is_none()).len()
    });
    row("lots", &|r| all.lots(|x| x.range == r).len());
    row("lots, open interest over the blow unknown", &|r| {
        all.lots(|x| x.range == r && x.marks.oi_hold.is_none())
            .len()
    });
    row("lots, funding unknown", &|r| {
        all.lots(|x| x.range == r && x.marks.fund.is_none()).len()
    });
    row("lots, 240-minute extreme unknown", &|r| {
        all.lots(|x| x.range == r && x.send_beyond.is_none()).len()
    });
    let s = &study.stamps;
    for (month, [files, early, at_stamp, later]) in &s.months {
        let _ = writeln!(
            out,
            "metrics {month}: files {files}, stamped early {early}, rows voting at the stamp {at_stamp} / 5 minutes on {later}"
        );
    }
    let _ = writeln!(
        out,
        "metrics files read {}: stamped early {}, stamp untold {} (dropped in the early days {})",
        s.files, s.early, s.untold, s.dropped
    );
    let _ = writeln!(out, "cells read with a band: {}", all.cells.get());
    out
}

pub fn write(study: &Study, cases: &[Cases], dir: &Path) -> Result<()> {
    let mut ids = Ids(HashMap::new());
    let all = All {
        sticks: study
            .sticks
            .iter()
            .map(|x| S {
                day: ids.of(&x.sym, x.t),
                x,
            })
            .collect(),
        lots: study
            .lots
            .iter()
            .map(|x| L {
                day: ids.of(&x.lot.sym, x.lot.t_blow),
                x,
            })
            .collect(),
        cells: Cell::new(0),
        days: &study.days,
    };
    let put = |name: &str, text: &str| {
        std::fs::write(dir.join(name), text).with_context(|| name.to_string())
    };
    put("sticks.tsv", &sticks_file(&all))?;
    let (t1, t2) = price_and_position(&all);
    put("t1_price.tsv", &t1)?;
    put("t2_position.tsv", &t2)?;
    let (t3, t3b) = mark_within_side(&all);
    put("t3_within_side.tsv", &t3)?;
    put("t3b_still_break.tsv", &t3b)?;
    put("t4_spot.tsv", &spot_table(&all))?;
    let (t5, books) = before_send(&all);
    put("t5_before_send.tsv", &t5)?;
    put("t5_books.tsv", &books)?;
    put("t6_climbing.tsv", &climbing(&all))?;
    put("t6_refused.tsv", &refused(&all))?;
    let mut rules = reading(&all);
    funding::reading(&all, &mut rules);
    put("reading.tsv", &rules)?;
    funding::write(&all, cases, dir)?;
    let c = counts(study, &all);
    put("counts.tsv", &c)?;
    println!("{c}");
    Ok(())
}
