//! Flight, prices only: from our price (the running extreme) the price goes on by a quarter of the way before it returns a quarter, within
//! 60 s of the send. Our limit fills at the first print beyond the price from `ts + 4`; the order lives 5 s.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{ensure, Result};

use super::data::{self, Print};
use super::marks::{self, Row};
use super::speed;
use super::stats::{self, Cell, Thirds};

/// The rule, frozen on the blind marks (`tip-quotes.md`): no order when `both` is under this. It is the lower third of `both` at the
/// third-of-way moments of the four days.
pub const RULE_BOTH: f64 = 0.244;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Outcome {
    /// the first print beyond our price, ms (`None`: none within 60 s)
    pub t_fill: Option<i64>,
    /// that print came within the order's life
    pub filled: bool,
    pub fly: bool,
    /// flew within 1 s of the fill
    pub fast: bool,
    /// a quarter back came first (neither `fly` nor `back`: 60 s ran out)
    pub back: bool,
}

/// `prints` sorted by time; `d` the stick's direction, `ext` our price.
pub fn outcome(prints: &[Print], d: i64, ref_p: i64, ext: i64, ts: i64) -> Outcome {
    let way = d * (ext - ref_p);
    let end = ts + data::WING;
    let from = prints.partition_point(|x| x.t < ts + 4);
    let mut rest = prints.iter().skip(from).take_while(|x| x.t <= end);
    // a taker of the other side must hit us: a sale when the stick falls
    let Some(first) = rest.find(|x| d * (x.p - ext) > 0 && x.bm == (d < 0)) else {
        return Outcome::default();
    };
    let gone = std::iter::once(first)
        .chain(rest)
        .map(|x| (x.t, 4 * d * (x.p - ext)))
        .find(|&(_, a)| a >= way || a <= -way);
    let back = gone.is_some_and(|(_, a)| a < way);
    let gone = gone.filter(|&(_, a)| a >= way);
    let fly = gone.is_some();
    Outcome {
        fast: gone.is_some_and(|(t, _)| t <= first.t + 1_000),
        t_fill: Some(first.t),
        filled: first.t <= ts + 5_004,
        fly,
        back,
    }
}

/// How long before the send the price last stood at our price or beyond, ms: the control of the 4 ms older clock.
pub fn age(prints: &[Print], d: i64, ext: i64, ts: i64) -> Option<i64> {
    prints
        .iter()
        .take_while(|x| x.t <= ts)
        .filter(|x| d * (x.p - ext) >= 0)
        .last()
        .map(|x| ts - x.t)
}

/// `both4` read from prints alone: the return of the print as of 4 ms before the send from the extreme reached by then, over the
/// return at the send. The control that says whether the quotes add anything.
pub fn print_back(prints: &[Print], d: i64, t0: i64, ts: i64, ret: i64, older: i64) -> Option<f64> {
    let mut seen = prints
        .iter()
        .skip_while(|x| x.t < t0 - 1_000)
        .take_while(|x| x.t <= ts - older)
        .map(|x| d * x.p)
        .peekable();
    seen.peek()?;
    let (mut far, mut last) = (i64::MIN, 0);
    for v in seen {
        far = far.max(v);
        last = v;
    }
    (ret > 0).then(|| f64_from_i64(far - last) / f64_from_i64(ret))
}

/// The second named reading: a print a quarter of the way beyond our price later than the send and no later than `ms` after it.
pub fn beyond(prints: &[Print], d: i64, ref_p: i64, ext: i64, ts: i64, ms: i64) -> bool {
    let way = d * (ext - ref_p);
    prints
        .iter()
        .skip_while(|x| x.t <= ts)
        .take_while(|x| x.t <= ts + ms)
        .any(|x| 4 * d * (x.p - ext) >= way)
}

/// The last print at the order's arrival (send + 4) is already beyond its price: a post-only order is refused.
pub fn refused(prints: &[Print], d: i64, ext: i64, ts: i64) -> bool {
    prints
        .iter()
        .take_while(|x| x.t <= ts + 4)
        .last()
        .is_some_and(|x| d * (x.p - ext) > 0)
}

/// The mark of the two named readings by Tokyo's clock, and the exchange's clock beside.
const CLOCKS: [(&str, &str); 2] = [
    ("Tokyo clock (named)", "bothT"),
    ("exchange clock (beside)", "both"),
];

fn low(r: &Row, mark: &str) -> Option<bool> {
    let v = r.value(mark);
    v.is_finite().then_some(v < RULE_BOTH)
}

/// Before any outcome: how many moments fall under 0.244 and how many above, and what ratio these counts can show.
pub fn counts(marks_tsv: &Path, out: &Path, set: &Set) -> Result<()> {
    let all = marks::read_rows(marks_tsv)?;
    let rows: Vec<&Row> = all.iter().filter(|r| set.days.contains(&r.day)).collect();
    let mut t = format!("## {}: moments by the mark, no outcome read\n\n| moment | clock | stratum | under 0.244 | 0.244 and above | detectable low / rest, 80 % power (model: rest 16 of 100; clustering x 1 / x 1.5) |\n|---|---|---|---|---|---|\n", set.name);
    for kind in [3_u8, 2] {
        for (clock, mark) in CLOCKS {
            let mut by: BTreeMap<String, [u32; 2]> = BTreeMap::new();
            for r in rows.iter().filter(|r| r.kind == kind) {
                let Some(l) = low(r, mark) else { continue };
                for name in strata(r)? {
                    if let Some(c) = by.entry(name).or_default().get_mut(usize::from(!l)) {
                        *c += 1;
                    }
                }
            }
            for (name, [a, b]) in &by {
                let power = |deff| speed::detectable(f64::from(*a), f64::from(*b), 0.16, deff);
                writeln!(
                    t,
                    "| {kind} | {clock} | {name} | {a} | {b} | {:.2} / {:.2} |",
                    power(1.0),
                    power(1.5)
                )?;
            }
        }
    }
    std::fs::write(out.join(format!("{}-counts.md", set.tag)), t)?;
    Ok(())
}

/// The second named reading: the price goes on beyond ours, under 0.244 against the rest, refused orders in and out.
fn on_beyond(rows: &[&Row], tapes: &[[bool; 3]], name: &str) -> Result<String> {
    let mut t = format!("## {name}: the price a quarter of the way beyond ours after the send, mark under 0.244 against the rest\n\n| moment | within | clock | refused orders | stratum | under: n, of 100 | rest: n, of 100 | under / rest [95 %] |\n|---|---|---|---|---|---|---|---|\n");
    for kind in [3_u8, 2] {
        for (i, within) in ["1 s", "5 s"].iter().enumerate() {
            for (clock, mark) in CLOCKS {
                for (pop, drop_refused) in [("in", false), ("out", true)] {
                    let mut cells: BTreeMap<String, BTreeMap<String, Cell>> = BTreeMap::new();
                    for (r, o) in rows.iter().zip(tapes) {
                        let [one, five, refused] = *o;
                        let Some(l) = low(r, mark) else { continue };
                        if r.kind != kind || (drop_refused && refused) {
                            continue;
                        }
                        let went = if i == 0 { one } else { five };
                        for s in strata(r)? {
                            let c = cells
                                .entry(s)
                                .or_default()
                                .entry(format!("{}|{}", r.coin, r.day))
                                .or_default();
                            if let Some(c) = c.get_mut(usize::from(!l)) {
                                c.0 += 1.0;
                                c.1 += f64::from(u8::from(went));
                            }
                        }
                    }
                    for (stratum, clusters) in &cells {
                        let th = stats::thirds(clusters, Some(0));
                        let at = |i: usize| {
                            (
                                th.n.get(i).copied().unwrap_or(0.0),
                                100.0 * th.share.get(i).copied().unwrap_or(f64::NAN),
                            )
                        };
                        let ((n0, s0), (n1, s1)) = (at(0), at(1));
                        writeln!(
                            t,
                            "| {kind} | {within} | {clock} | {pop} | {stratum} | {n0}, {s0:.1} | {n1}, {s1:.1} | {:.2} [{:.2} .. {:.2}] |",
                            th.ratio, th.ratio_band.0, th.ratio_band.1
                        )?;
                    }
                }
            }
        }
    }
    Ok(t)
}

/// The strata of one row: all, our side, the price step, the way at the send, the day.
fn strata(r: &Row) -> Result<[String; 5]> {
    Ok([
        "all".to_string(),
        if r.d < 0 { "long" } else { "short" }.to_string(),
        if r.step < 0.01 {
            "fine step"
        } else {
            "coarse step"
        }
        .to_string(),
        if r.way >= 0.05 {
            "way 5 % +"
        } else {
            "way 2.5-5 %"
        }
        .to_string(),
        data::date_of(r.day)?,
    ])
}

const TABLE_MARKS: [&str; 15] = [
    "ruleT", "rule", "rule4", "both4", "age", "both", "bothT", "mid_back", "back", "spread", "usd",
    "last", "air", "way", "step",
];

fn line(t: &Thirds) -> String {
    let mut s = String::new();
    for i in 0..3 {
        let n = t.n.get(i).copied().unwrap_or(0.0);
        let share = t.share.get(i).copied().unwrap_or(f64::NAN);
        let (lo, hi) = t.band.get(i).copied().unwrap_or((f64::NAN, f64::NAN));
        let _ = write!(
            s,
            "\t{n}\t{:.1}\t{:.1}\t{:.1}",
            100.0 * share,
            100.0 * lo,
            100.0 * hi
        );
    }
    let _ = write!(
        s,
        "\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.1}",
        t.worst + 1,
        t.ratio,
        t.ratio_band.0,
        t.ratio_band.1,
        100.0 * t.se_diff,
        100.0 * t.rest
    );
    s
}

/// The days of one reading: its name, its file, its days.
pub struct Set {
    pub name: &'static str,
    pub tag: &'static str,
    pub days: &'static [i64],
}

pub const FOUR: Set = Set {
    name: "four days",
    tag: "flight",
    days: &data::DISCOVERY,
};
pub const CHECK: Set = Set {
    name: "9 Dec",
    tag: "check",
    days: &[data::CHECK_DAY],
};
/// 2 - 10 November 2026 (part B; 1 November is one of the four).
pub const NINE: Set = Set {
    name: "2-10 Nov",
    tag: "nine",
    days: &[
        20_759, 20_760, 20_761, 20_762, 20_763, 20_764, 20_765, 20_766, 20_767,
    ],
};

/// The thirds' borders are always those of the four days (`base_tsv`).
pub fn run(
    marks_tsv: &Path,
    base_tsv: &Path,
    ticks: Option<&Path>,
    out: &Path,
    set: &Set,
) -> Result<()> {
    extend_last_day_to_month(1_798_761_600_000);
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let all = marks::read_rows(marks_tsv)?;
    let base = marks::read_rows(base_tsv)?;
    let rows: Vec<&Row> = all.iter().filter(|r| set.days.contains(&r.day)).collect();
    ensure!(!rows.is_empty(), "no rows of these days");
    let mut tapes: HashMap<&str, CoinTape> = HashMap::new();
    let mut outs = Vec::with_capacity(rows.len());
    let mut ages = Vec::with_capacity(rows.len());
    let mut prints4 = Vec::with_capacity(rows.len());
    let mut after = Vec::with_capacity(rows.len());
    let mut dump = "day\tcoin\td\tkind\tts\tway\tstep\tboth\tbothT\tfilled\tfly\n".to_string();
    for r in &rows {
        let tape = tapes
            .entry(r.coin.as_str())
            .or_insert_with(|| CoinTape::new(&ticks, &r.coin));
        let prints = data::tape(tape, r.ts - data::WING, r.ts + data::WING + 1);
        ages.push(age(&prints, r.d, r.ext, r.ts).map_or(f64::NAN, f64_from_i64));
        let o = outcome(&prints, r.d, r.ref_p, r.ext, r.ts);
        let on = |ms| beyond(&prints, r.d, r.ref_p, r.ext, r.ts, ms);
        after.push([on(1_000), on(5_000), refused(&prints, r.d, r.ext, r.ts)]);
        let called = prints
            .iter()
            .take_while(|x| x.t <= r.ts)
            .filter(|x| r.d * (r.ext - x.p) > 0)
            .last();
        let ret = called.map_or(0, |x| r.d * (r.ext - x.p));
        prints4.push(print_back(&prints, r.d, r.t0, r.ts, ret, 4));
        writeln!(
            dump,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.day,
            r.coin,
            r.d,
            r.kind,
            r.ts,
            r.way,
            r.step,
            r.value("both"),
            r.value("bothT"),
            u8::from(o.filled),
            u8::from(o.fly)
        )?;
        outs.push(o);
    }
    let (set, tag) = (set.name, set.tag);
    std::fs::write(
        out.join(format!("{tag}-beyond.md")),
        on_beyond(&rows, &after, set)?,
    )?;
    std::fs::write(out.join(format!("{tag}-rows.tsv")), dump)?;
    let mut table = "set\tkind\tpop\tstratum\tmark\tn1\ts1\tlo1\thi1\tn2\ts2\tlo2\thi2\tn3\ts3\tlo3\thi3\tworst_third\tratio\tratio_lo\tratio_hi\tse_diff\trest\n".to_string();
    for kind in [3_u8, 2] {
        for mark in TABLE_MARKS {
            // `rule` is two parts, not three: left out (first) and kept
            let (lo, hi) = if matches!(mark, "rule" | "rule4" | "ruleT") {
                (0.5, f64::MAX)
            } else if mark == "age" {
                // fixed: within the order's 4 ms, up to 50 ms, older
                (4.0, 50.0)
            } else {
                marks::borders(&base, kind, mark.strip_suffix('T').unwrap_or(mark))
            };
            // cells[(filled only, stratum)][coin-day]
            let mut cells: BTreeMap<(bool, String), BTreeMap<String, Cell>> = BTreeMap::new();
            for ((r, o), &age_ms) in rows
                .iter()
                .zip(&outs)
                .zip(&ages)
                .filter(|((r, _), _)| r.kind == kind)
            {
                let v = if mark == "age" {
                    age_ms
                } else if matches!(mark, "rule" | "rule4" | "ruleT") {
                    let both = r.value(match mark {
                        "rule" => "both",
                        "rule4" => "both4",
                        _ => "bothT",
                    });
                    if both.is_finite() {
                        f64::from(u8::from(both >= RULE_BOTH))
                    } else {
                        f64::NAN
                    }
                } else {
                    r.value(mark)
                };
                if !v.is_finite() {
                    continue;
                }
                let third = usize::from(v > lo) + usize::from(v > hi);
                for filled_only in [false, true] {
                    if filled_only && !o.filled {
                        continue;
                    }
                    for s in strata(r)? {
                        let c = cells
                            .entry((filled_only, s))
                            .or_default()
                            .entry(format!("{}|{}", r.coin, r.day))
                            .or_default();
                        if let Some(c) = c.get_mut(third) {
                            c.0 += 1.0;
                            c.1 += f64::from(u8::from(o.fly));
                        }
                    }
                }
            }
            let worst = matches!(
                mark,
                "rule" | "rule4" | "ruleT" | "both" | "bothT" | "both4"
            )
            .then_some(0);
            for ((filled_only, stratum), clusters) in &cells {
                let t = stats::thirds(clusters, worst);
                writeln!(
                    table,
                    "{set}\t{kind}\t{}\t{stratum}\t{mark}{}",
                    if *filled_only {
                        "would fill"
                    } else {
                        "all moments"
                    },
                    line(&t)
                )?;
            }
        }
    }
    std::fs::write(out.join(format!("{tag}.tsv")), table)?;
    // after the reading: the marks against a flight within 1 s of the fill, would-fill moments only
    let mut fast = format!("## {set}: would-fill moments, in flight within 1 s of the fill (of 100)\n\n| moment | mark under 0.244 | left out: n, of 100 | kept: n, of 100 |\n|---|---|---|---|\n");
    for kind in [2_u8, 3] {
        for name in ["both", "both4", "print4"] {
            let mut part = [(0_u32, 0_u32); 2];
            for ((r, o), p4) in rows.iter().zip(&outs).zip(&prints4) {
                if r.kind != kind || !o.filled {
                    continue;
                }
                let v = if name == "print4" {
                    p4.unwrap_or(f64::NAN)
                } else {
                    r.value(name)
                };
                if let Some(c) = v
                    .is_finite()
                    .then(|| usize::from(v >= RULE_BOTH))
                    .and_then(|i| part.get_mut(i))
                {
                    c.0 += 1;
                    c.1 += u32::from(o.fast);
                }
            }
            let [(n0, k0), (n1, k1)] = part;
            let pct = |k: u32, n: u32| 100.0 * f64::from(k) / f64::from(n);
            writeln!(
                fast,
                "| {kind} | {name} | {n0}, {:.0} | {n1}, {:.0} |",
                pct(k0, n0),
                pct(k1, n1)
            )?;
        }
    }
    std::fs::write(out.join(format!("{tag}-fast.md")), fast)?;
    Ok(())
}
