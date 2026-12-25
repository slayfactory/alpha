//! The tables of the three stages.

use super::stat::{self, Band, Lot};
use super::trade::{self, Bars, End, Entry, Trade, WORD};
use super::{Read, HOUR, SEC, WEEK};
use crate::notices::utc;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use chrono::Datelike;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// A word with fewer pairs is not read.
const LEAST: usize = 30;
const BAR1: usize = 45;
const BAR2: usize = 60;
/// the other side's distances
const OLD: Bars = Bars {
    far: Some(30),
    near: 15,
};

type Files = Vec<(String, String)>;

/// A row of the rows table: who, which way, when, how far.
#[derive(Clone, Copy)]
struct Spec {
    sign: i64,
    after: i64,
    bars: Bars,
    /// the first print of our side as our price, not the worst of its second
    first: bool,
}

const fn buy(sec: i64, bars: Bars) -> Spec {
    Spec {
        sign: 1,
        after: sec * SEC,
        bars,
        first: false,
    }
}

const WORD1: Spec = buy(30, WORD);
const WORD2: Spec = buy(5, WORD);

/// One pair traded by one rule.
#[derive(Clone, Copy)]
struct Done<'a> {
    r: &'a Read,
    e: Entry,
    t: Trade,
}

fn traded<'a>(set: &[&'a Read], s: Spec) -> Vec<Done<'a>> {
    set.iter()
        .filter_map(|&r| {
            let e = r.entry(s.after, s.sign, s.first)?;
            let t = trade::trade(&r.tape, e, s.sign, s.bars);
            Some(Done { r, e, t })
        })
        .collect()
}

fn lots(v: &[Done]) -> Vec<Lot> {
    v.iter().map(|d| (d.r.pair.day(), d.t.net)).collect()
}

fn pick<'a>(set: &[&'a Read], f: impl Fn(&Read) -> bool) -> Vec<&'a Read> {
    set.iter().copied().filter(|r| f(r)).collect()
}

fn heard(reads: &[Read], won: bool) -> Vec<&Read> {
    reads
        .iter()
        .filter(|r| r.pair.won == won && r.heard().is_some())
        .collect()
}

fn pinned(r: &Read) -> bool {
    r.heard().is_some_and(|(_, f)| trade::pinned(f))
}

fn year(r: &Read) -> i32 {
    chrono::DateTime::from_timestamp_millis(r.pair.stamp).map_or(0, |t| t.year())
}

fn half(r: &Read) -> String {
    chrono::DateTime::from_timestamp_millis(r.pair.stamp).map_or_else(String::new, |t| {
        format!("{}H{}", t.year(), 1 + t.month0() / 6)
    })
}

fn days(set: &[&Read]) -> usize {
    set.iter()
        .map(|r| r.pair.day())
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

const ROWS_HEAD: &str = "row\tpairs\tdays\tno_entry\tfar\tnear\tneither\tpaid\tpaid_pct\tpaid_lo\tpaid_hi\tmean_pct\tmean_lo\tmean_hi\tusd_500_model\n";

fn row(out: &mut String, name: &str, set: &[&Read], v: &[Done]) {
    let b = stat::band(&lots(v));
    let c = |e: End| v.iter().filter(|d| d.t.end == e).count();
    let paid = v.iter().filter(|d| d.t.net > 0.0).count();
    let _ = writeln!(
        out,
        "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{paid}\t{:.1}\t{:.1}\t{:.1}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.1}",
        v.len(),
        days(set),
        set.len() - v.len(),
        c(End::Far),
        c(End::Near),
        c(End::Neither),
        b.paid,
        b.paid_lo,
        b.paid_hi,
        b.mean,
        b.mean_lo,
        b.mean_hi,
        b.mean * 5.0,
    );
}

fn add(out: &mut String, name: &str, set: &[&Read], s: Spec) {
    row(out, name, set, &traded(set, s));
}

/// The critic's numbers on the seen pairs, by the same rules.
pub fn gate(reads: &[Read]) -> Files {
    let won = heard(reads, true);
    let other = heard(reads, false);
    let mut out = String::from(ROWS_HEAD);
    let first = |s: Spec| Spec { first: true, ..s };
    for (name, set) in [("won", &won), ("other", &other)] {
        for (at, s) in [("first", first(buy(5, OLD))), ("worst", buy(5, OLD))] {
            add(&mut out, &format!("{name} h+5 3/1.5 {at}"), set, s);
        }
        for (at, s) in [("first", first(WORD1)), ("worst", WORD1)] {
            add(&mut out, &format!("{name} h+30 10/5 {at}"), set, s);
        }
        let pin = pick(set, pinned);
        let pin5 = pick(set, |r| {
            r.heard()
                .is_some_and(|(_, f)| trade::pinned(f) && f.high >= 5.0)
        });
        for (at, s) in [("first", first(WORD2)), ("worst", WORD2)] {
            add(&mut out, &format!("{name} pinned h+5 10/5 {at}"), &pin, s);
            add(
                &mut out,
                &format!("{name} pinned-and-5pct h+5 10/5 {at}"),
                &pin5,
                s,
            );
        }
    }
    // the critic counted before its text 4: the pair whose first second goes under 3 % is one of its 16
    let all: Vec<&Read> = reads
        .iter()
        .filter(|r| r.pair.won && r.h.is_some())
        .collect();
    for (at, spec) in [("first", first(buy(5, OLD))), ("worst", buy(5, OLD))] {
        add(
            &mut out,
            &format!("won with h (the critic's 16) h+5 3/1.5 {at}"),
            &all,
            spec,
        );
    }
    for (at, spec) in [("first", first(WORD1)), ("worst", WORD1)] {
        add(
            &mut out,
            &format!("won with h (the critic's 16) h+30 10/5 {at}"),
            &all,
            spec,
        );
    }
    let head = format!(
        "gate: seen pairs {} read, without h {}, first second under 3 % {}, won heard {}, other heard {}\n",
        reads.len(),
        reads.iter().filter(|r| r.h.is_none()).count(),
        reads
            .iter()
            .filter(|r| r.h.is_some() && r.heard().is_none())
            .count(),
        won.len(),
        other.len()
    );
    vec![
        ("gate.txt".into(), format!("{head}{out}")),
        ("gate-pairs.tsv".into(), pair_rows(reads)),
    ]
}

const PAIR_HEAD: &str = "coin\tid\tstamp_utc\tkind\tnew_coin\th_ms\tjump_pct\tprints_1s\tback_pct\tpinned\tu_bp\tmoved_120s\trange_10min_pct\tstep_bp\twait5_ms\twait30_ms\tmissing\n";

fn u_bp(r: &Read) -> Option<f64> {
    let (_, f) = r.heard()?;
    (r.tape.usd24 > 0.0).then(|| f.usd / r.tape.usd24 * 1e4)
}

/// What is known by h + 5 s, a row a pair. The waits are times of prints only.
fn pair_rows(reads: &[Read]) -> String {
    let mut out = String::from(PAIR_HEAD);
    for r in reads {
        let p = &r.pair;
        let num = |x: Option<f64>| x.map_or_else(|| "-".to_string(), |x| format!("{x:.2}"));
        let wait = |sec: i64| {
            r.entry(sec * SEC, 1, true)
                .map_or_else(|| "-".to_string(), |e| e.wait.to_string())
        };
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}",
            p.coin,
            p.id,
            utc(p.stamp),
            if p.won { "won" } else { "other" },
            p.new_coin,
            r.h.map_or_else(|| "-".into(), |h| (h - p.stamp).to_string()),
            num(r.first.map(|f| f.jump)),
            r.first.map_or(0, |f| f.prints),
            num(r.first.map(|f| f.back)),
            if r.heard().is_some() {
                pinned(r).to_string()
            } else {
                "-".into()
            },
            num(u_bp(r)),
            r.moved_before,
            r.range10,
            r.step * 1e4,
            wait(5),
            wait(30),
            r.missing.join(","),
        );
    }
    out
}

/// The page's «Counted first».
pub fn blind(reads: &[Read]) -> Files {
    let mut out = String::from(
        "kind\tyear\tpairs\tdays\tposts\twithout_h\tfirst_second_under_3pct\theard\tpinned\tmoved_120s\tmoved_5pct_10min\tstep_under_1bp\n",
    );
    let mut groups: BTreeMap<(&str, i32), Vec<&Read>> = BTreeMap::new();
    for r in reads {
        let kind = if r.pair.won { "won" } else { "other" };
        groups.entry((kind, year(r))).or_default().push(r);
        groups.entry((kind, 0)).or_default().push(r);
    }
    for ((kind, y), set) in &groups {
        let n = |f: &dyn Fn(&Read) -> bool| set.iter().filter(|r| f(r)).count();
        let _ = writeln!(
            out,
            "{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            if *y == 0 {
                "all".to_string()
            } else {
                y.to_string()
            },
            set.len(),
            days(set),
            set.iter()
                .map(|r| r.pair.id)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            n(&|r| r.h.is_none()),
            n(&|r| r.h.is_some() && r.heard().is_none()),
            n(&|r| r.heard().is_some()),
            n(&pinned),
            n(&|r| r.heard().is_some() && r.moved_before),
            n(&|r| r.heard().is_some() && r.range10 >= 5.0),
            n(&|r| r.heard().is_some() && r.step < 0.0001),
        );
    }
    let won = heard(reads, true);
    let h: Vec<f64> = won
        .iter()
        .filter_map(|r| r.h.map(|h| f64_from_i64(h - r.pair.stamp)))
        .collect();
    let jump: Vec<f64> = won.iter().filter_map(|r| r.first.map(|f| f.jump)).collect();
    let prints: Vec<f64> = won
        .iter()
        .filter_map(|r| r.first.map(|f| f64_from_usize(f.prints)))
        .collect();
    let _ = writeln!(
        out,
        "won heard, middle: h {:.0} ms after the stamp, first second {:+.2} %, {:.0} prints in it; down first second {}",
        stat::median(h),
        stat::median(jump.clone()),
        stat::median(prints),
        jump.iter().filter(|&&x| x < 0.0).count()
    );
    for sec in [5, 30] {
        let w: Vec<f64> = won
            .iter()
            .filter_map(|r| r.entry(sec * SEC, 1, true))
            .map(|e| f64_from_i64(e.wait))
            .collect();
        let none = won.len() - w.len();
        let most = w.iter().copied().fold(0.0_f64, f64::max);
        let _ = writeln!(
            out,
            "won heard, wait for our price from h + {sec} s: middle {:.0} ms, longest {most:.0} ms, none within 10 min {none}",
            stat::median(w)
        );
    }
    let pin = won.iter().filter(|r| pinned(r)).count();
    for (name, n, bar) in [("word 1", won.len(), BAR1), ("word 2", pin, BAR2)] {
        let seen =
            stat::seen_at_80(n, bar).map_or_else(|| "-".into(), |x| format!("{x:.0} of 100"));
        let _ = writeln!(
            out,
            "{name}: {n} pairs ({}), seen at 80 of 100: {seen} (model, pairs of a day as independent)",
            if n < LEAST { "under 30: not read" } else { "read" }
        );
    }
    let missing: Vec<String> = reads.iter().flat_map(|r| r.missing.clone()).collect();
    let _ = writeln!(
        out,
        "days without a public file: {} {}",
        missing.len(),
        missing.join(", ")
    );
    vec![
        ("counted.txt".into(), out),
        ("blind-pairs.tsv".into(), pair_rows(reads)),
    ]
}

/// The word's trades in full: the usual measures over one lot, in time order.
fn measures(out: &mut String, name: &str, v: &[Done]) {
    let net: Vec<f64> = v.iter().map(|d| d.t.net).collect();
    let c = stat::curve(&net);
    let n = f64_from_usize(net.len().max(1));
    let mean = c.sum / n;
    let sd = (net.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
    let (mut mfe, mut mae) = (Vec::new(), Vec::new());
    for d in v {
        if let Some((_, f, a)) = trade::ways(&d.r.tape, d.e, 1) {
            mfe.push(f);
            mae.push(a);
        }
    }
    let top = mfe.iter().copied().fold(0.0_f64, f64::max);
    let low = mae.iter().copied().fold(0.0_f64, f64::min);
    let _ = writeln!(
        out,
        "{name}\t{}\t{:+.1}\t{:+.1}\t{:+.1}\t{:.1}\t{:.2}\t{:+.2}\t{:+.2}\t{}\t{:.0}\t{:.2}\t{top:.1}\t{:.2}\t{low:.1}\t{:+.0}",
        net.len(),
        c.sum,
        c.profit,
        c.loss,
        c.drawdown,
        if sd > 0.0 { mean / sd } else { 0.0 },
        c.best,
        c.worst,
        c.losses_in_row,
        f64_from_usize(v.iter().filter(|d| d.t.net > 0.0).count()) / n * 100.0,
        stat::median(mfe),
        stat::median(mae),
        c.sum * 5.0,
    );
}

/// The word without its largest coin, day and pair (by the sum of % after fees).
fn without_largest(out: &mut String, name: &str, set: &[&Read], v: &[Done]) {
    let top = |key: &dyn Fn(&Done) -> String| {
        let mut sums: BTreeMap<String, f64> = BTreeMap::new();
        for d in v {
            *sums.entry(key(d)).or_default() += d.t.net;
        }
        sums.into_iter()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
    };
    let coin = |d: &Done| d.r.pair.coin.clone();
    let day = |d: &Done| utc(d.r.pair.stamp).chars().take(10).collect::<String>();
    let pair = |d: &Done| format!("{} {}", d.r.pair.coin, utc(d.r.pair.stamp));
    for (what, key) in [
        ("coin", &coin as &dyn Fn(&Done) -> String),
        ("day", &day),
        ("pair", &pair),
    ] {
        if let Some(best) = top(key) {
            let kept: Vec<Done> = v.iter().copied().filter(|d| key(d) != best).collect();
            row(
                out,
                &format!("{name} without the largest {what} ({best})"),
                set,
                &kept,
            );
        }
    }
}

fn placebo_row(out: &mut String, name: &str, set: &[&Read], after: i64, pin: bool) {
    let mut v = Vec::new();
    let (mut none, mut not_pinned) = (0, 0);
    for &r in set {
        let Some((tape, Some(h))) = r.week.as_ref().map(|(t, h)| (t, *h)) else {
            none += 1;
            continue;
        };
        let Some(f) = trade::first_second(tape, h) else {
            none += 1;
            continue;
        };
        if pin && !trade::pinned(f) {
            not_pinned += 1;
            continue;
        }
        if let Some(e) = trade::entry(tape, h + after, 1, false) {
            v.push((r.pair.day(), trade::trade(tape, e, 1, WORD)));
        }
    }
    let l: Vec<Lot> = v.iter().map(|(d, t)| (*d, t.net)).collect();
    let b = stat::band(&l);
    let paid = v.iter().filter(|(_, t)| t.net > 0.0).count();
    let _ = writeln!(
        out,
        "{name}\t{}\t{paid}\t{:.1}\t{:.1}\t{:.1}\t{:+.2}\t{:+.2}\t{:+.2}\tno rise of 3 % or no file {none}, not pinned {not_pinned}",
        v.len(),
        b.paid,
        b.paid_lo,
        b.paid_hi,
        b.mean,
        b.mean_lo,
        b.mean_hi
    );
}

/// The same pairs bought at the same clock time one week earlier, no rise asked: what the coin does by itself.
fn clock_row(out: &mut String, name: &str, set: &[&Read], after: i64) {
    let mut v = Vec::new();
    let mut none = 0;
    for &r in set {
        let got = r.week.as_ref().zip(r.h).and_then(|((tape, _), h)| {
            let e = trade::entry(tape, h - WEEK + after, 1, false)?;
            Some((r.pair.day(), trade::trade(tape, e, 1, WORD)))
        });
        match got {
            Some(x) => v.push(x),
            None => none += 1,
        }
    }
    let l: Vec<Lot> = v.iter().map(|(d, t)| (*d, t.net)).collect();
    let b = stat::band(&l);
    let paid = v.iter().filter(|(_, t)| t.net > 0.0).count();
    let _ = writeln!(
        out,
        "{name}\t{}\t{paid}\t{:.1}\t{:.1}\t{:.1}\t{:+.2}\t{:+.2}\t{:+.2}\tno file or no print {none}",
        v.len(),
        b.paid,
        b.paid_lo,
        b.paid_hi,
        b.mean,
        b.mean_lo,
        b.mean_hi
    );
}

fn word_line(name: &str, b: Band, n: usize, bar: usize, read: bool, holm: bool) -> String {
    let yes = read && holm && b.paid >= f64_from_usize(bar) && b.paid_lo > 36.0;
    let what = if !read {
        "not read (under 30 pairs)"
    } else if yes {
        "yes"
    } else {
        "no"
    };
    format!(
        "{name}: {what}; pairs {n}, paid {:.1} of 100 (bar {bar}), 95 % band {:.1} to {:.1} (over 36 asked), p against 36 by days {:.4}, Holm {}; {:+.2} % a trade after fees ({:+.2} to {:+.2}); 500 $ lot {:+.1} $ a trade (model)\n",
        b.paid,
        b.paid_lo,
        b.paid_hi,
        b.p36,
        if holm { "passes" } else { "fails" },
        b.mean,
        b.mean_lo,
        b.mean_hi,
        b.mean * 5.0
    )
}

fn trade_rows(set: &[&Read]) -> String {
    let mut out = String::from(
        "coin\tstamp_utc\tkind\tword\tentry_ms_after_stamp\twait_ms\tentry_price_e8\tat_limit\tend\tend_ms\tnet_pct\tfor_pct\tagainst_pct\tway_1m\tway_5m\tway_30m\tway_60m\n",
    );
    for (word, s) in [("1", WORD1), ("2", WORD2)] {
        let set2 = if word == "2" {
            pick(set, pinned)
        } else {
            set.to_vec()
        };
        for d in traded(&set2, s) {
            let p = &d.r.pair;
            let w = trade::ways(&d.r.tape, d.e, 1);
            let (at, f, a) = w.unwrap_or_default();
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{word}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{:+.2}\t{f:+.2}\t{a:+.2}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}",
                p.coin,
                utc(p.stamp),
                if p.won { "won" } else { "other" },
                d.e.t - p.stamp,
                d.e.wait,
                d.e.p,
                at_limit(d.r, s.after),
                d.t.end,
                d.t.ms,
                d.t.net,
                at[0],
                at[1],
                at[2],
                at[3],
            );
        }
    }
    out
}

fn at_limit(r: &Read, after: i64) -> bool {
    r.h.and_then(|h| trade::at_limit(&r.tape, h + after, 1)) == Some(true)
}

/// A pair with `h` whose first second goes under 3 %: out of the words, a row of its own.
fn small(reads: &[Read], won: bool) -> Vec<&Read> {
    reads
        .iter()
        .filter(|r| r.pair.won == won && r.h.is_some() && r.first.is_some() && r.heard().is_none())
        .collect()
}

/// Every pair, in the words or not: both starts, the way at 60 min, the limit.
fn every_pair(reads: &[Read]) -> String {
    let mut out = String::from(
        "coin\tstamp_utc\tkind\tclass\tjump_pct\tat_limit_h5\twait5_ms\tnet5_pct\tway60_h5_pct\tat_limit_h30\twait30_ms\tnet30_pct\tway60_h30_pct\tweek_prints_2h\tweek_largest_1s_rise_pct\n",
    );
    for r in reads {
        let class = if r.heard().is_some() {
            "heard"
        } else if r.h.is_some() {
            "first second under 3 %"
        } else {
            "no h"
        };
        let _ = write!(
            out,
            "{}\t{}\t{}\t{class}\t{}",
            r.pair.coin,
            utc(r.pair.stamp),
            if r.pair.won { "won" } else { "other" },
            r.first
                .map_or_else(|| "-".into(), |f| format!("{:+.2}", f.jump)),
        );
        for s in [WORD2, WORD1] {
            match r.entry(s.after, 1, false) {
                Some(e) => {
                    let t = trade::trade(&r.tape, e, 1, WORD);
                    let way = trade::ways(&r.tape, e, 1).unwrap_or_default().0[3];
                    let _ = write!(
                        out,
                        "\t{}\t{}\t{:+.2}\t{way:+.2}",
                        at_limit(r, s.after),
                        e.wait,
                        t.net
                    );
                }
                None => out.push_str("\t-\t-\t-\t-"),
            }
        }
        match r.week.as_ref() {
            Some((tape, _)) => {
                let rise = trade::best_rise(tape, r.pair.stamp - WEEK, HOUR).map_or(0.0, |b| b.0);
                let _ = write!(out, "\t{}\t{rise:.2}", tape.t.len());
            }
            None => out.push_str("\t-\t-"),
        }
        out.push('\n');
    }
    out
}

/// The two words, the rows without a word, the placebo.
pub fn words(reads: &[Read]) -> Files {
    let won = heard(reads, true);
    let other = heard(reads, false);
    let pin = pick(&won, pinned);
    let one = traded(&won, WORD1);
    let two = traded(&pin, WORD2);
    let (b1, b2) = (stat::band(&lots(&one)), stat::band(&lots(&two)));
    let (read1, read2) = (one.len() >= LEAST, two.len() >= LEAST);
    let holm = stat::holm([read1.then_some(b1.p36), read2.then_some(b2.p36)]);
    let mut text = word_line(
        "word 1 (won, from h + 30 s, + 10 / - 5)",
        b1,
        one.len(),
        BAR1,
        read1,
        holm[0],
    );
    text.push_str(&word_line(
        "word 2 (won pinned, from h + 5 s, + 10 / - 5)",
        b2,
        two.len(),
        BAR2,
        read2,
        holm[1],
    ));

    let mut rows = String::from(ROWS_HEAD);
    row(&mut rows, "word 1", &won, &one);
    row(&mut rows, "word 2", &pin, &two);
    for sec in [5, 10, 60, 300] {
        add(
            &mut rows,
            &format!("won from h+{sec} 10/5"),
            &won,
            buy(sec, WORD),
        );
    }
    for (name, sec, far, near) in [
        ("3/1.5", 5, Some(30), 15),
        ("3/1.5", 30, Some(30), 15),
        ("5/5", 30, Some(50), 50),
        ("20/5", 30, Some(200), 50),
        ("10/10", 30, Some(100), 100),
        ("an hour, stop 5", 30, None, 50),
    ] {
        add(
            &mut rows,
            &format!("won from h+{sec} {name}"),
            &won,
            buy(sec, Bars { far, near }),
        );
    }
    let first = Spec {
        first: true,
        ..WORD1
    };
    add(
        &mut rows,
        "won from h+30 10/5, first print as our price",
        &won,
        first,
    );
    add(
        &mut rows,
        "won pinned from h+5 10/5, first print as our price",
        &pin,
        Spec {
            first: true,
            ..WORD2
        },
    );
    let groups: Vec<(String, Vec<&Read>)> = vec![
        ("new coin".into(), pick(&won, |r| r.pair.new_coin)),
        (
            "added to a coin Upbit had".into(),
            pick(&won, |r| !r.pair.new_coin),
        ),
        ("2024".into(), pick(&won, |r| year(r) == 2024)),
        ("2025".into(), pick(&won, |r| year(r) == 2025)),
        ("2024H1".into(), pick(&won, |r| half(r) == "2024H1")),
        ("2024H2".into(), pick(&won, |r| half(r) == "2024H2")),
        ("2025H1".into(), pick(&won, |r| half(r) == "2025H1")),
        ("2025H2".into(), pick(&won, |r| half(r) == "2025H2")),
        ("pinned".into(), pin.clone()),
        ("not pinned".into(), pick(&won, |r| !pinned(r))),
        (
            "price step under 1 bp".into(),
            pick(&won, |r| r.step < 0.0001),
        ),
        (
            "price step 1 bp and over".into(),
            pick(&won, |r| r.step >= 0.0001),
        ),
        (
            "moved 1 % in the 120 s before".into(),
            pick(&won, |r| r.moved_before),
        ),
        (
            "without the moved 1 % before".into(),
            pick(&won, |r| !r.moved_before),
        ),
        (
            "moved 5 % in the 10 min before".into(),
            pick(&won, |r| r.range10 >= 5.0),
        ),
        (
            "without the moved 5 % before".into(),
            pick(&won, |r| r.range10 < 5.0),
        ),
        (
            "first second 5 % and more".into(),
            pick(&won, |r| r.first.is_some_and(|f| f.jump.abs() >= 5.0)),
        ),
        (
            "first second under 5 %".into(),
            pick(&won, |r| r.first.is_some_and(|f| f.jump.abs() < 5.0)),
        ),
    ];
    let mut us: Vec<f64> = won.iter().filter_map(|r| u_bp(r)).collect();
    us.sort_by(f64::total_cmp);
    let mid = stat::median(us);
    let by_u = [
        (
            format!("u over {mid:.1} bp"),
            pick(&won, |r| u_bp(r).is_some_and(|u| u > mid)),
        ),
        (
            format!("u at most {mid:.1} bp"),
            pick(&won, |r| u_bp(r).is_some_and(|u| u <= mid)),
        ),
    ];
    for (name, set) in groups.iter().chain(&by_u) {
        add(&mut rows, &format!("word 1: {name}"), set, WORD1);
    }
    for (name, set) in groups.iter().filter(|g| g.0 == "2024" || g.0 == "2025") {
        let p = pick(set, pinned);
        add(&mut rows, &format!("word 2: {name}"), &p, WORD2);
    }
    without_largest(&mut rows, "word 1", &won, &one);
    without_largest(&mut rows, "word 2", &pin, &two);

    // without won: does not decide
    for sec in [5, 30] {
        for (name, far, near) in [("-3 before +1.5", 30, 15), ("-10 before +5", 100, 50)] {
            add(
                &mut rows,
                &format!("without won (does not decide): sold from h+{sec} {name}"),
                &other,
                Spec {
                    sign: -1,
                    after: sec * SEC,
                    bars: Bars {
                        far: Some(far),
                        near,
                    },
                    first: false,
                },
            );
        }
    }
    add(
        &mut rows,
        "without won (does not decide): bought as word 1",
        &other,
        WORD1,
    );

    let under = small(reads, true);
    let under_other = small(reads, false);
    for sec in [30, 5] {
        add(
            &mut rows,
            &format!("won, first second under 3 %, from h+{sec} 10/5"),
            &under,
            buy(sec, WORD),
        );
        add(
            &mut rows,
            &format!("without won, first second under 3 % (does not decide), from h+{sec} 10/5"),
            &under_other,
            buy(sec, WORD),
        );
    }
    for (word, set, spec) in [("word 1", &won, WORD1), ("word 2", &pin, WORD2)] {
        let at = pick(set, |r| at_limit(r, spec.after));
        let off = pick(set, |r| !at_limit(r, spec.after));
        add(
            &mut rows,
            &format!("{word}: price at our start at the limit"),
            &at,
            spec,
        );
        add(
            &mut rows,
            &format!("{word} without the pairs at the limit"),
            &off,
            spec,
        );
    }
    let under30 = traded(&under, WORD1);
    let under5 = traded(&under, WORD2);

    let mut ways =
        String::from("set\tpairs\tway_1m\tway_5m\tway_30m\tway_60m\tfor_middle\tagainst_middle\n");
    for (name, set) in [
        ("word 1", &one),
        ("word 2", &two),
        ("won, first second under 3 %, h+30", &under30),
        ("won, first second under 3 %, h+5", &under5),
    ] {
        let got: Vec<_> = set
            .iter()
            .filter_map(|d| trade::ways(&d.r.tape, d.e, 1))
            .collect();
        let m =
            |f: &dyn Fn(&([f64; 4], f64, f64)) -> f64| stat::median(got.iter().map(f).collect());
        let _ = writeln!(
            ways,
            "{name}\t{}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}",
            got.len(),
            m(&|x| x.0[0]),
            m(&|x| x.0[1]),
            m(&|x| x.0[2]),
            m(&|x| x.0[3]),
            m(&|x| x.1),
            m(&|x| x.2)
        );
    }

    let mut measured = String::from(
        "word\ttrades\tnet_sum_pct\tgross_profit_pct\tgross_loss_pct\tmax_drawdown_pct\tsharpe_per_trade\tbest_pct\tworst_pct\tlosses_in_row\twin_pct\tfor_middle\tfor_worst\tagainst_middle\tagainst_worst\tsum_usd_500_model\n",
    );
    measures(&mut measured, "word 1", &one);
    measures(&mut measured, "word 2", &two);
    for (name, set, spec) in [("word 1", &one, WORD1), ("word 2", &two, WORD2)] {
        let lim = set.iter().filter(|d| at_limit(d.r, spec.after)).count();
        let _ = writeln!(
            text,
            "{name}: the price at our start stands at the exchange's limit in {lim} of {} trades",
            set.len()
        );
    }

    let mut placebo = String::from(
        "placebo (one week earlier)\ttrades\tpaid\tpaid_pct\tpaid_lo\tpaid_hi\tmean_pct\tmean_lo\tmean_hi\tcounted_out\n",
    );
    placebo_row(
        &mut placebo,
        "word 1 rule on the won pairs",
        &won,
        30 * SEC,
        false,
    );
    clock_row(
        &mut placebo,
        "same clock time as h + 30 s, no rise asked (added after the words)",
        &won,
        30 * SEC,
    );
    clock_row(
        &mut placebo,
        "same clock time as h + 5 s, no rise asked, the pinned pairs (added after the words)",
        &pin,
        5 * SEC,
    );
    placebo_row(
        &mut placebo,
        "word 2 rule on the won pairs",
        &won,
        5 * SEC,
        true,
    );

    vec![
        ("words.txt".into(), text),
        ("rows.tsv".into(), rows),
        ("ways.tsv".into(), ways),
        ("measures.tsv".into(), measured),
        ("placebo.tsv".into(), placebo),
        ("trades.tsv".into(), trade_rows(&won)),
        ("every-pair.tsv".into(), every_pair(reads)),
    ]
}
