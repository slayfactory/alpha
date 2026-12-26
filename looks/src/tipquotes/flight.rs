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
    let fly = std::iter::once(first)
        .chain(rest)
        .map(|x| 4 * d * (x.p - ext))
        .find(|&a| a >= way || a <= -way)
        .is_some_and(|a| a >= way);
    Outcome {
        t_fill: Some(first.t),
        filled: first.t <= ts + 5_004,
        fly,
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

const TABLE_MARKS: [&str; 14] = [
    "rule", "rule4", "both4", "age", "both", "bothT", "mid_back", "back", "spread", "usd", "last",
    "air", "way", "step",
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

/// `check`: 9 Dec alone, the thirds' borders still those of the four days.
pub fn run(marks_tsv: &Path, ticks: Option<&Path>, out: &Path, check: bool) -> Result<()> {
    extend_last_day_to_month(1_798_761_600_000);
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let all = marks::read_rows(marks_tsv)?;
    let days: Vec<i64> = if check {
        vec![data::CHECK_DAY]
    } else {
        data::DISCOVERY.to_vec()
    };
    let rows: Vec<&Row> = all.iter().filter(|r| days.contains(&r.day)).collect();
    ensure!(!rows.is_empty(), "no rows of these days");
    let mut tapes: HashMap<&str, CoinTape> = HashMap::new();
    let mut outs = Vec::with_capacity(rows.len());
    let mut ages = Vec::with_capacity(rows.len());
    let mut dump = "day\tcoin\td\tkind\tts\tway\tstep\tboth\tbothT\tfilled\tfly\n".to_string();
    for r in &rows {
        let tape = tapes
            .entry(r.coin.as_str())
            .or_insert_with(|| CoinTape::new(&ticks, &r.coin));
        let prints = data::tape(tape, r.ts - data::WING, r.ts + data::WING + 1);
        ages.push(age(&prints, r.d, r.ext, r.ts).map_or(f64::NAN, f64_from_i64));
        let o = outcome(&prints, r.d, r.ref_p, r.ext, r.ts);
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
    let set = if check { "9 Dec" } else { "four days" };
    let tag = if check { "check" } else { "flight" };
    std::fs::write(out.join(format!("{tag}-rows.tsv")), dump)?;
    let mut table = "set\tkind\tpop\tstratum\tmark\tn1\ts1\tlo1\thi1\tn2\ts2\tlo2\thi2\tn3\ts3\tlo3\thi3\tworst_third\tratio\tratio_lo\tratio_hi\tse_diff\trest\n".to_string();
    for kind in [3_u8, 2] {
        for mark in TABLE_MARKS {
            // `rule` is two parts, not three: left out (first) and kept
            let (lo, hi) = if mark == "rule" || mark == "rule4" {
                (0.5, f64::MAX)
            } else if mark == "age" {
                // fixed: within the order's 4 ms, up to 50 ms, older
                (4.0, 50.0)
            } else {
                marks::borders(&all, kind, mark.strip_suffix('T').unwrap_or(mark))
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
                } else if mark == "rule" || mark == "rule4" {
                    let both = r.value(if mark == "rule" { "both" } else { "both4" });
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
            let worst = matches!(mark, "rule" | "rule4" | "both" | "bothT" | "both4").then_some(0);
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
    Ok(())
}
