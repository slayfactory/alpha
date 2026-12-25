//! The contracts of the seen days: every variant of the pair, one row a contract, and the sums over them.

use super::data::{date, load};
use super::sim::{self, Cfg, Clock, Close, Data, Filter, Out, DAY, MIN};
use super::{need, Args, Stage};
use crate::notices::{columns, utc};
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// a post this close before the ban leaves no time to enter
const REACT_MS: i64 = MIN;
/// the settlement average since 11.11.2024
pub const WINDOW: i64 = 30;
const XS: [f64; 5] = [0.02, 0.03, 0.05, 0.08, 0.12];
const DS: [f64; 4] = [0.02, 0.03, 0.05, 0.08];

pub struct Event {
    pub coin: String,
    pub post: i64,
    pub ban: i64,
    pub end: i64,
}

impl Event {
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

    fn sym(&self) -> String {
        format!("{}USDT", self.coin)
    }

    fn days(&self) -> [String; 2] {
        [date(self.end - DAY), date(self.end)]
    }
}

fn events(a: &Args) -> Result<Vec<Event>> {
    let bans = columns(
        need(a.bans.as_ref(), "bans")?,
        &["coin", "from_ms", "to_ms"],
    )?;
    let pairs = columns(need(a.pairs.as_ref(), "pairs")?, &["coin", "post_ms"])?;
    let mut out = Vec::new();
    for row in bans {
        let [coin, from, to] = row.as_slice() else {
            continue;
        };
        // the first post that names the coin: a settlement is often told by a spot or a swap post
        let post = pairs
            .iter()
            .filter(|p| p.first() == Some(coin))
            .filter_map(|p| p.get(1)?.parse::<i64>().ok())
            .min()
            .with_context(|| format!("no post of {coin}"))?;
        out.push(Event {
            coin: coin.clone(),
            post,
            ban: from.parse()?,
            end: to.parse()?,
        });
    }
    out.sort_by(|a, b| (a.end, &a.coin).cmp(&(b.end, &b.coin)));
    Ok(out)
}

fn want(events: &[Event], out: &Path) -> Result<String> {
    let mut urls = String::new();
    let mut funding = String::new();
    for e in events {
        let s = e.sym();
        for d in e.days() {
            let _ = writeln!(
                urls,
                "data/futures/um/daily/aggTrades/{s}/{s}-aggTrades-{d}.zip\t{s}-aggTrades-{d}.csv"
            );
            for kind in ["indexPriceKlines", "markPriceKlines"] {
                let _ = writeln!(
                    urls,
                    "data/futures/um/daily/{kind}/{s}/1m/{s}-1m-{d}.zip\t{s}-{kind}-{d}.csv"
                );
            }
        }
        let _ = writeln!(funding, "{s}\t{}\t{}", e.end - 4 * DAY, e.end);
    }
    std::fs::write(out.join("files.tsv"), urls)?;
    std::fs::write(out.join("funding.tsv"), funding)?;
    Ok(format!("contracts {}", events.len()))
}

struct Variant {
    name: String,
    cfg: Cfg,
    /// the same half hour a day before
    placebo: bool,
}

fn variants() -> Vec<Variant> {
    let mut out = Vec::new();
    for x in XS {
        let p = x * 100.0;
        let mut add = |name: &str, cfg: Cfg, placebo: bool| {
            out.push(Variant {
                name: format!("x{p:.0} {name}"),
                cfg,
                placebo,
            });
        };
        let brief = Cfg {
            x,
            filter: Filter::Both,
            bound: Some(0.10),
            start_min: 30,
            leg_usd: 500.0,
            long: true,
            short: true,
        };
        let cap = Cfg {
            filter: Filter::Clamp,
            ..brief
        };
        for (tag, b) in [("", brief), ("cap_", cap)] {
            let mut row =
                |name: &str, cfg: Cfg, placebo: bool| add(&format!("{tag}{name}"), cfg, placebo);
            row("base", b, false);
            row(
                "bound15",
                Cfg {
                    bound: Some(0.15),
                    ..b
                },
                false,
            );
            row("start60", Cfg { start_min: 60, ..b }, false);
            row("long_only", Cfg { short: false, ..b }, false);
            row("short_only", Cfg { long: false, ..b }, false);
            row(
                "leg1000",
                Cfg {
                    leg_usd: 1_000.0,
                    ..b
                },
                false,
            );
            row(
                "leg5000",
                Cfg {
                    leg_usd: 5_000.0,
                    ..b
                },
                false,
            );
            row("placebo", b, true);
        }
        add(
            "nobound",
            Cfg {
                bound: None,
                ..brief
            },
            false,
        );
        add(
            "oneside",
            Cfg {
                filter: Filter::OneSided,
                ..brief
            },
            false,
        );
    }
    out
}

/// The settlement price of one contract
struct Settle {
    price: f64,
    average: f64,
}

fn settle(d: &Data, e: &Event) -> Result<Settle> {
    let average = sim::mean_index(&d.index, e.end - WINDOW * MIN, e.end)
        .with_context(|| format!("{}: no index in the average", e.coin))?;
    let price = sim::block_price(&d.prints, e.end)
        .with_context(|| format!("{}: no print at or after the settlement", e.coin))?;
    Ok(Settle { price, average })
}

fn play(d: &Data, e: &Event, v: &Variant, s: &Settle) -> Result<Out> {
    let shift = if v.placebo { DAY } else { 0 };
    // the placebo's entry is a minute before its own half hour
    let entry = if v.placebo {
        e.end - shift - (v.cfg.start_min + 1) * MIN
    } else {
        e.entry(v.cfg.start_min)
    };
    let clock = Clock {
        entry,
        end: e.end - shift,
        window: WINDOW,
    };
    let close = if v.placebo {
        Close::Market
    } else {
        Close::At(s.price)
    };
    sim::run(d, &v.cfg, &clock, close).with_context(|| format!("{} {}: no print", e.coin, v.name))
}

struct Line<'a> {
    e: &'a Event,
    pnl: f64,
}

fn sum(v: &[&Line]) -> f64 {
    v.iter().map(|l| l.pnl).sum()
}

/// One `T` is one bet.
fn by_end<'a>(v: &[&Line<'a>]) -> Vec<f64> {
    let mut m: BTreeMap<i64, f64> = BTreeMap::new();
    for l in v {
        *m.entry(l.e.end).or_default() += l.pnl;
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
    let ends = by_end(v);
    let best_end = ends.iter().copied().fold(f64::MIN, f64::max);
    let worst = v.iter().map(|l| l.pnl).fold(f64::MAX, f64::min);
    let mean = ends.iter().sum::<f64>() / f64_from_usize(ends.len().max(1));
    let _ = writeln!(
        table,
        "{variant}\t{set}\t{}\t{}\t{:.2}\t{worst:.2}\t{}\t{}\t{:.2}\t{mean:.2}\t{}",
        v.len(),
        v.iter().filter(|l| l.pnl > 0.0).count(),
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
        let no_bob: Vec<&Line> = v
            .iter()
            .filter(|l| l.e.coin != "1000000BOB")
            .copied()
            .collect();
        sums(table, variant, &format!("{label}, without BOB"), &no_bob);
        let mut best = v.clone();
        best.sort_by(|a, b| b.pnl.total_cmp(&a.pnl));
        sums(
            table,
            variant,
            &format!("{label}, without the best two"),
            best.get(2..).unwrap_or_default(),
        );
    }
    let cannot: Vec<&Line> = lines.iter().filter(|l| !l.e.enterable()).collect();
    sums(table, variant, "could not be entered", &cannot);
}

fn minute(x: Option<i64>) -> String {
    x.map_or_else(|| "-".into(), |m| format!("-{m}"))
}

fn seen(a: &Args, events: &[Event]) -> Result<String> {
    let dir = need(a.files.as_ref(), "files")?;
    let all = variants();
    let mut rows = String::from("variant\tcoin\tT_utc\tenterable\tpnl_usd\tfunding_usd\tup_filled\tdn_filled\tup_first_min\tdn_first_min\tup_beyond_usd\tdn_beyond_usd\tneed_usd\tagainst_pct\tlate_entry\tentry_long\tentry_short\n");
    let mut lines: Vec<Vec<Line>> = all.iter().map(|_| Vec::new()).collect();
    let mut prices = String::from("coin\tT_utc\tpost_utc\tban_utc\tentry_utc\tenterable\tsettle_price\tindex_average\tdiff_pct\tnamed\tfunding_moments_held\n");
    let mut second = String::from("coin\tT_utc\tenterable\toff_F_pct\td_pct\tpnl_usd\n");
    let mut second_lines: Vec<Vec<Line>> = DS.iter().map(|_| Vec::new()).collect();
    for e in events {
        let d = load(dir, &e.sym(), &e.days())?;
        let s = settle(&d, e)?;
        let diff = (s.price / s.average - 1.0) * 100.0;
        let entry = e.entry(WINDOW);
        let held = d
            .funding
            .iter()
            .filter(|f| f.0 > entry && f.0 < e.end)
            .count();
        let _ = writeln!(
            prices,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.7}\t{diff:+.3}\t{}\t{held}",
            e.coin,
            utc(e.end),
            utc(e.post),
            utc(e.ban),
            utc(entry),
            e.enterable(),
            s.price,
            s.average,
            if diff.abs() > 0.3 { "differs" } else { "" },
        );
        for (v, out) in all.iter().zip(&mut lines) {
            let o = play(&d, e, v, &s)?;
            let _ = writeln!(
                rows,
                "{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.3}\t{:.3}\t{}\t{}\t{:.0}\t{:.0}\t{:.2}\t{:.2}\t{}\t{}\t{}",
                v.name,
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
                o.late,
                o.entry_long,
                o.entry_short,
            );
            out.push(Line { e, pnl: o.pnl });
        }
        let clock = Clock {
            entry,
            end: e.end,
            window: WINDOW,
        };
        for (min_d, out) in DS.iter().zip(&mut second_lines) {
            let (off, pnl) = sim::toward(&d, &clock, *min_d, 500.0, s.price)
                .with_context(|| format!("{}: the second form", e.coin))?;
            if let Some(pnl) = pnl {
                let _ = writeln!(
                    second,
                    "{}\t{}\t{}\t{:+.2}\t{:.0}\t{pnl:.2}",
                    e.coin,
                    utc(e.end),
                    e.enterable(),
                    off * 100.0,
                    min_d * 100.0
                );
                out.push(Line { e, pnl });
            }
        }
    }
    let mut table = String::from(SUMS_HEAD);
    for (v, l) in all.iter().zip(&lines) {
        sets(&mut table, &v.name, l);
    }
    for (min_d, l) in DS.iter().zip(&second_lines) {
        sets(
            &mut table,
            &format!("toward F, off {:.0} %", min_d * 100.0),
            l,
        );
    }
    std::fs::write(a.out.join("rows.tsv"), rows)?;
    std::fs::write(a.out.join("sums.tsv"), table)?;
    std::fs::write(a.out.join("settle.tsv"), prices)?;
    std::fs::write(a.out.join("second.tsv"), second)?;
    Ok(format!(
        "contracts {}, variants {}",
        events.len(),
        all.len()
    ))
}

pub fn run(a: &Args) -> Result<String> {
    let events = events(a)?;
    match a.stage {
        Stage::SeenWant => want(&events, &a.out),
        _ => seen(a, &events),
    }
}
