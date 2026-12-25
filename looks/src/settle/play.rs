//! The contracts of one set of days: every variant of the pair, one row a contract, the sums over them and the word. The
//! seen days and the past go through the same code.

use super::data::{date, load};
use super::sim::{self, Cfg, Clock, Close, Data, Out, DAY, MIN};
use super::tape;
use super::word::{self, Reading, Word};
use crate::notices::{columns, utc};
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// a post this close before the ban leaves no time to enter
const REACT_MS: i64 = MIN;
/// from 2025-08-06 the posts say forced orders of the last hour go out without the insurance fund
const RULE_FROM: i64 = 1_754_438_400_000;
/// a contract the exchange's public list no longer holds: 15 %
const DEFAULT_BOUND: (f64, f64) = (0.85, 1.15);
const LEG_USD: f64 = 500.0;
/// the named trade and the line of the larger share
const NAMED: f64 = 0.08;
const SHARE: f64 = 0.03;
const XS: [f64; 5] = [0.02, SHARE, 0.05, NAMED, 0.12];
const DS: [f64; 4] = [0.02, 0.03, 0.05, 0.08];
/// his bar of winners, shown beside the word
const HIS_SHARE: (usize, usize) = (9, 10);

pub struct Event {
    pub coin: String,
    pub post: i64,
    pub ban: i64,
    pub end: i64,
    /// minutes of the settlement average
    pub window: i64,
    /// (`multiplierDown`, `multiplierUp`) of the contract, and whether the list holds it
    pub bound: (f64, f64),
    pub listed: bool,
}

impl Event {
    pub fn new(
        bounds: &BTreeMap<String, (f64, f64)>,
        coin: &str,
        post: i64,
        ban: i64,
        end: i64,
        window: i64,
    ) -> Self {
        let own = bounds.get(&format!("{coin}USDT"));
        Self {
            coin: coin.to_string(),
            post,
            ban,
            end,
            window,
            bound: own.copied().unwrap_or(DEFAULT_BOUND),
            listed: own.is_some(),
        }
    }

    pub fn enterable(&self) -> bool {
        self.ban - self.post >= REACT_MS
    }

    /// A minute before the limits start, or the last minute before the ban.
    pub fn entry(&self, start_min: i64) -> i64 {
        let wanted = self.end - (start_min + 1) * MIN;
        if self.enterable() {
            wanted.min(self.ban - MIN)
        } else {
            wanted
        }
    }

    /// `minutes` before the end, never before a minute after the post.
    fn early(&self, minutes: i64) -> i64 {
        let wanted = self.end - minutes * MIN;
        if self.enterable() {
            wanted.max(self.post + REACT_MS).min(self.entry(30))
        } else {
            wanted
        }
    }

    pub fn sym(&self) -> String {
        format!("{}USDT", self.coin)
    }

    fn days(&self) -> [String; 2] {
        [date(self.end - DAY), date(self.end)]
    }
}

/// `symbol -> (multiplierDown, multiplierUp)` of the table of the exchange's public list.
pub fn bounds(path: &Path) -> Result<BTreeMap<String, (f64, f64)>> {
    columns(path, &["symbol", "multiplierDown", "multiplierUp"])?
        .iter()
        .map(|row| {
            let [symbol, down, up] = row.as_slice() else {
                anyhow::bail!("{}: a short line", path.display());
            };
            Ok((symbol.clone(), (down.parse()?, up.parse()?)))
        })
        .collect()
}

/// The files of the reader: `files.tsv` (zip path, csv name) and `funding.tsv` (symbol, from, to).
pub fn want(events: &[Event], out: &Path) -> Result<()> {
    let mut urls = BTreeSet::new();
    let mut funding = String::new();
    for e in events {
        let s = e.sym();
        for d in e.days() {
            urls.insert(format!(
                "data/futures/um/daily/aggTrades/{s}/{s}-aggTrades-{d}.zip\t{s}-aggTrades-{d}.csv"
            ));
            for kind in ["indexPriceKlines", "markPriceKlines"] {
                urls.insert(format!(
                    "data/futures/um/daily/{kind}/{s}/1m/{s}-1m-{d}.zip\t{s}-{kind}-{d}.csv"
                ));
            }
        }
        let _ = writeln!(funding, "{s}\t{}\t{}", e.end - 4 * DAY, e.end);
    }
    let urls: String = urls.into_iter().map(|l| l + "\n").collect();
    std::fs::write(out.join("files.tsv"), urls)?;
    std::fs::write(out.join("funding.tsv"), funding)?;
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Pair,
    /// the same half hour a day before
    Placebo,
    /// no pair: the two limits laid before the ban
    Laid,
}

struct Variant {
    name: String,
    cfg: Cfg,
    form: Form,
    /// the entry this many minutes before the end, instead of before the limits
    early: Option<i64>,
}

fn base(x: f64) -> Cfg {
    Cfg {
        x,
        down: DEFAULT_BOUND.0,
        up: DEFAULT_BOUND.1,
        reject: false,
        start_min: 30,
        leg_usd: LEG_USD,
        long: true,
        short: true,
        lone: None,
    }
}

fn name(x: f64, row: &str) -> String {
    format!("x{:.0} {row}", x * 100.0)
}

fn variants() -> Vec<Variant> {
    let mut out = Vec::new();
    for x in XS {
        let b = base(x);
        let mut add = |row: &str, cfg: Cfg, form: Form, early: Option<i64>| {
            out.push(Variant {
                name: name(x, row),
                cfg,
                form,
                early,
            });
        };
        add("base", b, Form::Pair, None);
        add("rejected", Cfg { reject: true, ..b }, Form::Pair, None);
        if x.total_cmp(&NAMED).is_ne() && x.total_cmp(&SHARE).is_ne() {
            continue;
        }
        let pairs = [
            (
                "lone_1pct",
                Cfg {
                    lone: Some(0.01),
                    ..b
                },
            ),
            ("start60", Cfg { start_min: 60, ..b }),
            ("long_only", Cfg { short: false, ..b }),
            ("short_only", Cfg { long: false, ..b }),
            (
                "leg1000",
                Cfg {
                    leg_usd: 1_000.0,
                    ..b
                },
            ),
            (
                "leg5000",
                Cfg {
                    leg_usd: 5_000.0,
                    ..b
                },
            ),
        ];
        for (row, cfg) in pairs {
            add(row, cfg, Form::Pair, None);
        }
        add("entry_T-240", b, Form::Pair, Some(240));
        add("limits_before_ban_no_pair", b, Form::Laid, None);
        add("placebo", b, Form::Placebo, None);
    }
    out
}

/// The settlement price of one contract
struct Settle {
    price: f64,
    average: f64,
    /// no print at or after the settlement: the index's average stands in
    no_block: bool,
}

fn settle(d: &Data, e: &Event) -> Result<Settle> {
    let average = sim::mean_index(&d.index, e.end - e.window * MIN, e.end)
        .with_context(|| format!("{}: no index in the average", e.coin))?;
    let block = sim::block_price(&d.prints, e.end);
    Ok(Settle {
        price: block.unwrap_or(average),
        average,
        no_block: block.is_none(),
    })
}

fn clock(e: &Event, v: &Variant) -> Clock {
    let shift = if v.form == Form::Placebo { DAY } else { 0 };
    let entry = if v.form == Form::Placebo {
        e.end - shift - (v.cfg.start_min + 1) * MIN
    } else if let Some(minutes) = v.early {
        e.early(minutes)
    } else {
        e.entry(v.cfg.start_min)
    };
    Clock {
        entry,
        end: e.end - shift,
        window: e.window,
    }
}

fn cfg_of(e: &Event, v: &Variant) -> Cfg {
    Cfg {
        down: e.bound.0,
        up: e.bound.1,
        ..v.cfg
    }
}

fn play(d: &Data, e: &Event, v: &Variant, s: &Settle) -> Option<Out> {
    let cfg = cfg_of(e, v);
    let c = clock(e, v);
    match v.form {
        Form::Pair => sim::run(d, &cfg, &c, Close::At(s.price)),
        Form::Placebo => sim::run(d, &cfg, &c, Close::Market),
        Form::Laid => sim::laid(d, &cfg, &c, s.price),
    }
}

/// The named trade on one contract again, minute by minute.
fn opened(out: &mut String, d: &Data, e: &Event, v: &Variant, s: &Settle) {
    let mut seen = Vec::new();
    let _ = sim::run_taped(
        d,
        &cfg_of(e, v),
        &clock(e, v),
        Close::At(s.price),
        &mut seen,
    );
    tape::minutes(out, e, &seen);
}

struct Line<'a> {
    e: &'a Event,
    o: Out,
}

fn line<'a>(e: &'a Event, pnl: f64) -> Line<'a> {
    Line {
        e,
        o: Out {
            pnl,
            ..Out::default()
        },
    }
}

fn sum(v: &[&Line]) -> f64 {
    v.iter().map(|l| l.o.pnl).sum()
}

/// One `T` is one bet.
fn bets(v: &[&Line], value: impl Fn(&Out) -> f64) -> Vec<f64> {
    let mut m: BTreeMap<i64, f64> = BTreeMap::new();
    for l in v {
        *m.entry(l.e.end).or_default() += value(&l.o);
    }
    m.into_values().collect()
}

fn sd(v: &[f64]) -> Option<f64> {
    if v.len() < 2 {
        return None;
    }
    let m = v.iter().sum::<f64>() / f64_from_usize(v.len());
    Some((v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / f64_from_usize(v.len() - 1)).sqrt())
}

/// One row of the sums: a set of contracts.
fn sums(table: &mut String, variant: &str, set: &str, v: &[&Line]) {
    if v.is_empty() {
        return;
    }
    let ends = bets(v, |o| o.pnl);
    let best_end = ends.iter().copied().fold(f64::MIN, f64::max);
    let worst = v.iter().map(|l| l.o.pnl).fold(f64::MAX, f64::min);
    let mean = ends.iter().sum::<f64>() / f64_from_usize(ends.len().max(1));
    let _ = writeln!(
        table,
        "{variant}\t{set}\t{}\t{}\t{:.2}\t{worst:.2}\t{}\t{}\t{:.2}\t{mean:.2}\t{}",
        v.len(),
        v.iter().filter(|l| l.o.pnl > 0.0).count(),
        sum(v),
        ends.len(),
        ends.iter().filter(|p| **p > 0.0).count(),
        sum(v) - best_end,
        sd(&ends).map_or_else(|| "-".into(), |s| format!("{s:.2}")),
    );
}

const SUMS_HEAD: &str = "variant\tset\tcontracts\tabove_zero\tsum_usd\tworst_usd\tt_moments\tt_above_zero\tsum_without_best_t\tmean_per_t\tsd_per_t\n";

fn sets(table: &mut String, variant: &str, lines: &[Line]) {
    let all: Vec<&Line> = lines.iter().collect();
    let ent: Vec<&Line> = lines.iter().filter(|l| l.e.enterable()).collect();
    for (label, v) in [("all", &all), ("enterable", &ent)] {
        sums(table, variant, label, v);
        let mut best = v.clone();
        best.sort_by(|a, b| b.o.pnl.total_cmp(&a.o.pnl));
        for (cut, n) in [("best", 1), ("best two", 2)] {
            let rest = best.get(n..).unwrap_or_default();
            sums(table, variant, &format!("{label}, without the {cut}"), rest);
        }
        let no_bob: Vec<&Line> = v
            .iter()
            .filter(|l| l.e.coin != "1000000BOB")
            .copied()
            .collect();
        if no_bob.len() < v.len() {
            sums(table, variant, &format!("{label}, without BOB"), &no_bob);
        }
    }
    let part = |keep: &dyn Fn(&Event) -> bool| -> Vec<&Line> {
        ent.iter().filter(|l| keep(l.e)).copied().collect()
    };
    let cannot: Vec<&Line> = lines.iter().filter(|l| !l.e.enterable()).collect();
    sums(table, variant, "could not be entered", &cannot);
    sums(
        table,
        variant,
        "before 6.08.2025",
        &part(&|e| e.end < RULE_FROM),
    );
    sums(
        table,
        variant,
        "from 6.08.2025",
        &part(&|e| e.end >= RULE_FROM),
    );
    sums(table, variant, "60-min average", &part(&|e| e.window == 60));
    sums(table, variant, "30-min average", &part(&|e| e.window == 30));
    let years: BTreeSet<String> = ent.iter().map(|l| year(l.e.end)).collect();
    for y in years {
        sums(table, variant, &y, &part(&|e| year(e.end) == y));
    }
}

fn year(t: i64) -> String {
    utc(t).chars().take(4).collect()
}

fn minute(x: Option<i64>) -> String {
    x.map_or_else(|| "-".into(), |m| format!("-{m}"))
}

const ROWS_HEAD: &str = "variant\tcoin\tT_utc\tenterable\tpnl_usd\tfunding_usd\tup_filled\tdn_filled\tup_first_min\tdn_first_min\tup_beyond_usd\tdn_beyond_usd\tneed_usd\tagainst_pct\torders_on_bound\tentry_long\tentry_short\n";

fn row(rows: &mut String, variant: &str, e: &Event, o: &Out) {
    let _ = writeln!(
        rows,
        "{variant}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.3}\t{:.3}\t{}\t{}\t{:.0}\t{:.0}\t{:.2}\t{:.2}\t{}\t{}\t{}",
        e.coin,
        utc(e.end),
        e.enterable(),
        o.pnl,
        o.funding,
        o.up_frac,
        o.dn_frac,
        minute(o.up_min),
        minute(o.dn_min),
        o.up_beyond,
        o.dn_beyond,
        o.need,
        o.against,
        o.on_bound,
        o.entry_long,
        o.entry_short,
    );
}

/// What the profit is made of, by contract and in sum.
fn split(table: &mut String, variant: &str, lines: &[Line]) {
    let mut total = [0.0; 4];
    let one = |table: &mut String, coin: &str, t: &str, o: [f64; 4], on: String| {
        let _ = writeln!(
            table,
            "{variant}\t{coin}\t{t}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{on}",
            o[0], o[1], o[2], o[3]
        );
    };
    for l in lines {
        let o = [l.o.pnl, l.o.dist, l.o.pnl - l.o.dist - l.o.costs, l.o.costs];
        for (a, v) in total.iter_mut().zip(o) {
            *a += v;
        }
        let on = l.o.on_bound.to_string();
        one(table, &l.e.coin, &utc(l.e.end), o, on);
    }
    one(table, "sum", "-", total, "-".into());
}

fn names(lines: &[&Line], keep: impl Fn(&Out) -> bool) -> String {
    let v: Vec<String> = lines
        .iter()
        .filter(|l| keep(&l.o))
        .map(|l| format!("{} {}", l.e.coin, date(l.e.end)))
        .collect();
    if v.is_empty() {
        "none".into()
    } else {
        format!("{}: {}", v.len(), v.join(", "))
    }
}

fn reading(out: &mut String, r: &Reading) {
    let _ = writeln!(
        out,
        "bets n {}; sum {:.2}; without the best T {:.2}; mean per T {:.2}; error {:.2}; t {:.3}; mean - t x error {:.2}; mean + t x error {:.2}",
        r.n,
        r.sum,
        r.without_best,
        r.mean,
        r.error,
        r.t,
        r.mean - r.t * r.error,
        r.mean + r.t * r.error,
    );
}

/// The word on the named trade over the contracts that could be entered, and what is printed under it.
fn say(named: &[Line], share: &[Line]) -> String {
    let used: Vec<&Line> = named.iter().filter(|l| l.e.enterable()).collect();
    let beside: Vec<&Line> = share.iter().filter(|l| l.e.enterable()).collect();
    let mut out = String::new();
    let Some(r) = word::read(&bets(&used, |o| o.pnl)) else {
        return "fewer than two bets: no word\n".into();
    };
    let _ = writeln!(
        out,
        "The named trade, x {:.0} %, moved onto the contract's own bound, contracts that could be entered.",
        NAMED * 100.0
    );
    let _ = writeln!(out, "WORD: {}", r.word.text());
    reading(&mut out, &r);
    let needed = (r.n * HIS_SHARE.0).div_ceil(HIS_SHARE.1);
    let _ = writeln!(
        out,
        "T above zero {} of {}; contracts above zero {} of {}; 90 % needs {needed}: {}",
        r.above_zero,
        r.n,
        used.iter().filter(|l| l.o.pnl > 0.0).count(),
        used.len(),
        if r.above_zero >= needed {
            "reached"
        } else {
            "not reached"
        },
    );
    if let Some(bare) = word::read(&bets(&used, |o| o.dist + o.costs)) {
        let _ = writeln!(
            out,
            "without F running while a leg is alone (distance, entry, fees): sum {:.2}, the word would be: {}",
            bare.sum,
            bare.word.text()
        );
        if r.word == Word::Pays && bare.word != Word::Pays {
            let _ = writeln!(out, "THE YES RESTS ON F RUNNING WHILE A LEG IS ALONE.");
        }
    }
    let _ = writeln!(
        out,
        "orders on the bound: {}",
        names(&used, |o| o.on_bound > 0)
    );
    let _ = writeln!(
        out,
        "entry print more than 1 s late: {}",
        names(&used, |o| o.late_buy > 0 || o.late_sell > 0)
    );
    if let Some(s) = word::read(&bets(&beside, |o| o.pnl)) {
        let _ = writeln!(
            out,
            "beside, x {:.0} % (the line of the larger share): sum {:.2}; T above zero {} of {}; contracts {} of {}",
            SHARE * 100.0,
            s.sum,
            s.above_zero,
            s.n,
            beside.iter().filter(|l| l.o.pnl > 0.0).count(),
            beside.len()
        );
    }
    out
}

struct Tables {
    rows: String,
    contracts: String,
    second: String,
}

fn contract(t: &mut String, d: &Data, e: &Event, s: &Settle) {
    let diff = (s.price / s.average - 1.0) * 100.0;
    let entry = e.entry(30);
    let held = d
        .funding
        .iter()
        .filter(|f| f.0 > entry && f.0 < e.end)
        .count();
    let note = if s.no_block {
        "no print at T: the index average"
    } else if diff.abs() > 0.3 {
        "differs"
    } else {
        ""
    };
    let late = |buy: bool| {
        sim::market(&d.prints, entry, buy).map_or_else(|| "-".into(), |m| m.1.to_string())
    };
    let _ = writeln!(
        t,
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{:.7}\t{diff:+.3}\t{note}\t{}\t{}\t{held}",
        e.coin,
        utc(e.end),
        utc(e.post),
        utc(e.ban),
        utc(entry),
        e.enterable(),
        e.window,
        e.bound.0,
        e.bound.1,
        e.listed,
        s.price,
        s.average,
        late(true),
        late(false),
    );
}

fn second_form<'a>(
    t: &mut Tables,
    lines: &mut [Vec<Line<'a>>],
    d: &Data,
    e: &'a Event,
    s: &Settle,
) {
    let clock = Clock {
        entry: e.entry(30),
        end: e.end,
        window: e.window,
    };
    for (min_d, out) in DS.iter().zip(lines) {
        let Some((off, Some(pnl))) = sim::toward(d, &clock, *min_d, LEG_USD, s.price) else {
            continue;
        };
        let _ = writeln!(
            t.second,
            "{}\t{}\t{}\t{:+.2}\t{:.0}\t{pnl:.2}",
            e.coin,
            utc(e.end),
            e.enterable(),
            off * 100.0,
            min_d * 100.0
        );
        out.push(line(e, pnl));
    }
}

/// Every table and the word over `events`, whose files are under `dir`.
pub fn all(events: &[Event], dir: &Path, out: &Path) -> Result<String> {
    let all = variants();
    let mut t = Tables {
        rows: String::from(ROWS_HEAD),
        contracts: String::from("coin\tT_utc\tpost_utc\tban_utc\tentry_utc\tenterable\twindow_min\tbound_down\tbound_up\tbound_listed\tsettle_price\tindex_average\tdiff_pct\tnamed\tlate_buy_s\tlate_sell_s\tfunding_moments_held\n"),
        second: String::from("coin\tT_utc\tenterable\toff_F_pct\td_pct\tpnl_usd\n"),
    };
    let mut lines: Vec<Vec<Line>> = all.iter().map(|_| Vec::new()).collect();
    let mut second_lines: Vec<Vec<Line>> = DS.iter().map(|_| Vec::new()).collect();
    let mut dropped = String::from("variant\tcoin\tT_utc\tcause\n");
    let mut minutes = String::from(tape::MINUTES_HEAD);
    let mut hours = String::from(tape::INDEX_HEAD);
    let named = name(NAMED, "base");
    for e in events {
        let d = load(dir, &e.sym(), &e.days())?;
        let s = settle(&d, e)?;
        contract(&mut t.contracts, &d, e, &s);
        tape::index(&mut hours, e, &d);
        for (v, out) in all.iter().zip(&mut lines) {
            let Some(o) = play(&d, e, v, &s) else {
                let _ = writeln!(
                    dropped,
                    "{}\t{}\t{}\tno print or no index for it",
                    v.name,
                    e.coin,
                    utc(e.end)
                );
                continue;
            };
            row(&mut t.rows, &v.name, e, &o);
            if v.name == named && o.pnl.abs() > tape::BIG {
                opened(&mut minutes, &d, e, v, &s);
            }
            out.push(Line { e, o });
        }
        second_form(&mut t, &mut second_lines, &d, e, &s);
    }
    let mut table = String::from(SUMS_HEAD);
    let mut parts = String::from(
        "variant\tcoin\tT_utc\tpnl_usd\tdistance_usd\tf_running_usd\tentry_fees_funding_usd\torders_on_bound\n",
    );
    for (v, l) in all.iter().zip(&lines) {
        sets(&mut table, &v.name, l);
        if v.name.ends_with(" base") {
            split(&mut parts, &v.name, l);
        }
    }
    for (min_d, l) in DS.iter().zip(&second_lines) {
        let label = format!("toward F, off {:.0} %", min_d * 100.0);
        sets(&mut table, &label, l);
    }
    let of = |x: f64| -> &[Line] {
        let wanted = name(x, "base");
        all.iter()
            .position(|v| v.name == wanted)
            .and_then(|i| lines.get(i))
            .map_or(&[], Vec::as_slice)
    };
    let word = say(of(NAMED), of(SHARE));
    for (file, text) in [
        ("rows.tsv", &t.rows),
        ("sums.tsv", &table),
        ("split.tsv", &parts),
        ("settle.tsv", &t.contracts),
        ("second.tsv", &t.second),
        ("dropped.tsv", &dropped),
        ("minutes.tsv", &minutes),
        ("index.tsv", &hours),
        ("word.txt", &word),
    ] {
        std::fs::write(out.join(file), text)?;
    }
    Ok(format!(
        "contracts {}, variants {}\n{word}",
        events.len(),
        all.len()
    ))
}
