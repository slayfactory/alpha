//! What the rule means for live's own orders on these days, a description: how many it leaves out, of them filled and dead at once, the R.
//! Beside: does the mark 8 ms before a late fill tell flight better than the mark at the send.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::{extend_last_day_to_month, CoinTape};
use anyhow::{Context, Result};

use super::data::{self, Arrival, Print, Quote, Stick};
use super::flight;
use super::marks::{self, Mark, Moment};
use super::stats;

pub struct Order {
    pub grid: String,
    pub month: String,
    pub coin: String,
    pub d: i64,
    pub t_send: i64,
    pub t_gone: i64,
    pub price: i64,
    pub fine: bool,
    pub filled: bool,
    pub usd: f64,
    pub stop: f64,
    pub net: f64,
}

/// The fill print of a filled order and whether the price went through the stop within 0.1 s and 1 s of it.
pub fn fill_and_dead(o: &Order, prints: &[Print]) -> (Option<i64>, bool, bool) {
    let sale = o.d < 0;
    let fill = prints
        .iter()
        .skip(prints.partition_point(|x| x.t < o.t_send + 4))
        .take_while(|x| x.t <= o.t_gone.max(o.t_send + 5_004))
        .find(|x| o.d * (x.p - o.price) > 0 && x.bm == sale)
        .map(|x| x.t)
        .filter(|_| o.filled);
    let Some(tf) = fill else {
        return (None, false, false);
    };
    let (dead100, dead1s) = dead_after(o, prints, tf);
    (fill, dead100, dead1s)
}

/// Whether the price went through the stop within 0.1 s and 1 s of the fill at `tf`.
pub fn dead_after(o: &Order, prints: &[Print], tf: i64) -> (bool, bool) {
    let stop = level(o);
    let dead = prints
        .iter()
        .skip(prints.partition_point(|x| x.t < tf))
        .take_while(|x| x.t <= tf + 1_000)
        .find(|x| f64_from_i64(o.d) * (f64_from_i64(x.p) - stop) >= 0.0)
        .map(|x| x.t - tf);
    (dead.is_some_and(|d| d <= 100), dead.is_some())
}

pub fn orders(path: &Path, keep: impl Fn(i64) -> bool) -> Result<Vec<Order>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "grid", "month", "coin", "sd", "t_send", "t_gone", "price", "fine", "filled", "usd",
            "stop", "net",
        ],
    )?;
    let mut out = Vec::new();
    for l in lines {
        let l = l?;
        let [grid, month, coin, sd, t_send, t_gone, price, fine, filled, usd, stop, net] =
            tsv::fields(&l, &at)?;
        let t_send: i64 = t_send.parse()?;
        let day = data::day_of(t_send);
        if coin == "LYNUSDT" || !keep(day) {
            continue;
        }
        out.push(Order {
            grid: grid.to_string(),
            month: month.to_string(),
            coin: coin.to_string(),
            d: -sd.parse::<i64>()?,
            t_send,
            t_gone: t_gone.parse()?,
            price: data::e8(price).context("price")?,
            fine: fine == "1",
            filled: filled == "1",
            usd: usd.parse()?,
            stop: stop.parse()?,
            net: net.parse()?,
        });
    }
    Ok(out)
}

#[derive(Default, Clone)]
struct Got {
    day: i64,
    matched: bool,
    at_send: Option<Mark>,
    older: Option<Mark>,
    tokyo: Option<Mark>,
    /// the mark as seen 8 ms before the fill (fills later than 8 ms)
    late: Option<Mark>,
    fill_ms: Option<i64>,
    dead100: bool,
    dead1s: bool,
    fly: bool,
    r: f64,
    filled: bool,
    /// ms from the last print at our price to the send
    age: Option<i64>,
    print4: Option<f64>,
}

fn level(o: &Order) -> f64 {
    f64_from_i64(o.price) * (1.0 + f64_from_i64(o.d) * o.stop)
}

fn one(o: &Order, s: Option<&Stick>, prints: &[Print], q: &[Quote], arrivals: &[Arrival]) -> Got {
    let mut g = Got {
        day: data::day_of(o.t_send),
        r: if o.filled { o.usd * o.net / 5.0 } else { 0.0 },
        filled: o.filled,
        ..Got::default()
    };
    let (fill, dead100, dead1s) = fill_and_dead(o, prints);
    g.fill_ms = fill.map(|t| t - o.t_send);
    (g.dead100, g.dead1s) = (dead100, dead1s);
    g.age = flight::age(prints, o.d, o.price, o.t_send);
    let Some(s) = s else { return g };
    g.matched = true;
    g.fly = fill.is_some() && flight::outcome(prints, o.d, s.ref_p, o.price, o.t_send).fly;
    let Some(p) = prints.iter().take_while(|x| x.t <= o.t_send).last() else {
        return g;
    };
    let (ret, way) = (o.d * (o.price - p.p), o.d * (o.price - s.ref_p));
    if ret <= 0 || way <= 0 {
        return g;
    }
    let m = Moment {
        kind: 2,
        ts: o.t_send,
        ext: o.price,
        p: p.p,
    };
    g.print4 = flight::print_back(prints, o.d, s.t0, o.t_send, ret, 4);
    g.at_send = marks::at_send(q, s, &m, 0);
    g.older = marks::at_send(q, s, &m, 4);
    g.tokyo = marks::in_tokyo(q, arrivals, s, &m);
    if let Some(tf) = fill.filter(|t| t - o.t_send > 8) {
        g.late = marks::mark(
            q,
            (s.t0 - 1_000) * 1_000,
            (tf - 8 + 1) * 1_000,
            o.d,
            o.price,
            f64_from_i64(ret),
            f64_from_i64(way),
        );
    }
    g
}

#[derive(Default, Clone, Copy)]
struct Sum {
    orders: f64,
    filled: f64,
    dead100: f64,
    dead1s: f64,
    fly: f64,
    r: f64,
}

impl Sum {
    fn add(&mut self, g: &Got) {
        self.orders += 0.25;
        if g.filled {
            self.filled += 0.25;
        }
        self.dead100 += 0.25 * f64::from(u8::from(g.dead100));
        self.dead1s += 0.25 * f64::from(u8::from(g.dead1s));
        self.fly += 0.25 * f64::from(u8::from(g.fly));
        self.r += 0.25 * g.r;
    }

    fn row(&self) -> String {
        format!(
            "{:.1} | {:.1} | {:.1} | {:.1} | {:.0} | {:.0} | {:+.1}",
            self.orders,
            self.filled,
            self.dead100,
            self.dead1s,
            100.0 * self.dead1s / self.filled,
            100.0 * self.fly / self.filled,
            self.r
        )
    }
}

fn borders(rows: &[marks::Row], kind: u8, name: &str) -> f64 {
    marks::borders(rows, kind, name).0
}

/// `base_tsv`: the marks of the four days (the borders of the side rows). `blind`: no print after a send, counts only.
pub fn run(
    sticks: &[Stick],
    orders_tsv: &Path,
    base_tsv: &Path,
    quotes: &Path,
    ticks: Option<&Path>,
    out: &Path,
    (set, blind): (&flight::Set, bool),
) -> Result<()> {
    extend_last_day_to_month(1_798_761_600_000);
    let ticks = ticks.map_or_else(|| ROOT.into(), Path::to_path_buf);
    let rows = marks::read_rows(base_tsv)?;
    let days = set.days;
    let all = orders(orders_tsv, |day| {
        days.contains(&day) || (set.tag == "flight" && day == data::CHECK_DAY)
    })?;
    let mut tapes: HashMap<String, CoinTape> = HashMap::new();
    let mut files: HashMap<(String, i64), (Vec<Quote>, Vec<Arrival>)> = HashMap::new();
    let mut got = Vec::with_capacity(all.len());
    for o in &all {
        let day = data::day_of(o.t_send);
        let s = sticks
            .iter()
            .filter(|s| {
                s.coin == o.coin && s.d == o.d && s.t0 <= o.t_send && o.t_send <= s.t0 + data::WING
            })
            .max_by_key(|s| s.t0);
        let (q, arrivals) = match files.entry((o.coin.clone(), day)) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                let date = data::date_of(day)?;
                let qp = quotes.join(format!("{}-{date}.q", o.coin));
                let ap = quotes.join(format!("{}-{date}.tr", o.coin));
                let q = if qp.exists() {
                    data::read_quotes(&qp)?
                } else {
                    Vec::new()
                };
                let a = if ap.exists() {
                    data::read_arrivals(&ap)?
                } else {
                    Vec::new()
                };
                e.insert((q, a))
            }
        };
        let tape = tapes
            .entry(o.coin.clone())
            .or_insert_with(|| CoinTape::new(&ticks, &o.coin));
        let to = if blind {
            o.t_send + 1
        } else {
            o.t_send + 70_000
        };
        let prints = data::tape(tape, o.t_send - 60_000, to);
        got.push(one(o, s, &prints, q, arrivals));
    }
    if blind {
        let mut md = "# Live's orders by the named rule, blind (a grid = sum of four / 4)\n\n| part | orders | filled |\n|---|---|---|\n".to_string();
        let mut parts: BTreeMap<&str, Sum> = BTreeMap::new();
        for g in &got {
            let part = match g.tokyo {
                Some(m) if m.both < flight::RULE_BOTH => "left out",
                Some(_) => "kept",
                None => "no mark",
            };
            parts.entry(part).or_default().add(g);
            parts.entry("all").or_default().add(g);
        }
        for (p, s) in &parts {
            writeln!(md, "| {p} | {:.1} | {:.1} |", s.orders, s.filled)?;
        }
        std::fs::write(out.join("live-blind.md"), md)?;
        return Ok(());
    }
    let mut tsvt = "grid\tcoin\td\tt_send\tday\tmatched\tfilled\tfill_ms\tdead100\tdead1s\tfly\tr\tboth\tboth4\tbothT\tmid_back\tmid_back_late\tboth_late\n".to_string();
    for (o, g) in all.iter().zip(&got) {
        let v = |m: Option<Mark>, f: fn(Mark) -> f64| m.map_or(f64::NAN, f);
        writeln!(
            tsvt,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            o.grid,
            o.coin,
            o.d,
            o.t_send,
            g.day,
            u8::from(g.matched),
            u8::from(g.filled),
            g.fill_ms.map_or(-1, |x| x),
            u8::from(g.dead100),
            u8::from(g.dead1s),
            u8::from(g.fly),
            g.r,
            v(g.at_send, |m| m.both),
            v(g.older, |m| m.both),
            v(g.tokyo, |m| m.both),
            v(g.at_send, |m| m.mid_back),
            v(g.late, |m| m.mid_back),
            v(g.late, |m| m.both),
        )?;
    }
    std::fs::write(out.join("live.tsv"), tsvt)?;
    let mut md = "# Live's orders on the days (a grid = sum of four / 4)\n\n| days | rule | part | orders | filled | stopped <= 0.1 s | stopped <= 1 s | of 100 filled, stopped <= 1 s | of 100 filled, in flight | R |\n|---|---|---|---|---|---|---|---|---|---|\n".to_string();
    let four: Vec<&Got> = got
        .iter()
        .filter(|g| data::DISCOVERY.contains(&g.day))
        .collect();
    let check: Vec<&Got> = got.iter().filter(|g| g.day == data::CHECK_DAY).collect();
    let both: Vec<&Got> = got.iter().collect();
    let sets = if set.tag == "nine" {
        vec![(set.name, &both)]
    } else {
        vec![("four days", &four), ("9 Dec", &check), ("all five", &both)]
    };
    for (days, set) in sets {
        for (rule, border, mark) in [
            ("the rule (`both`)", flight::RULE_BOTH, 0),
            ("`both` < 2 % border", borders(&rows, 2, "both"), 0),
            ("same, 4 ms older", flight::RULE_BOTH, 1),
            ("same, Tokyo's clock (Tardis days)", flight::RULE_BOTH, 2),
        ] {
            let mut parts: BTreeMap<&str, Sum> = BTreeMap::new();
            for g in set {
                let m = match mark {
                    0 => g.at_send,
                    1 => g.older,
                    _ => g.tokyo,
                };
                let part = match m {
                    Some(m) if m.both < border => "left out",
                    Some(_) => "kept",
                    None => "no mark",
                };
                parts.entry(part).or_default().add(g);
                parts.entry("all").or_default().add(g);
            }
            for (part, s) in &parts {
                writeln!(
                    md,
                    "| {days} | {rule} ({border:.3}) | {part} | {} |",
                    s.row()
                )?;
            }
        }
    }
    // the second use: fills later than 8 ms, a cancel could still arrive
    let late: Vec<&Got> = got.iter().filter(|g| g.late.is_some()).collect();
    let dead = |g: &&Got| g.dead1s;
    let fly = |g: &&Got| g.fly;
    writeln!(md, "\n## Fills later than 8 ms after the send: {} lots over four grids ({} in flight, {} stopped within 1 s)\n\nAUC of the mark (low = still flying): the chance a flying / dead lot has the LOWER mark than another; 50 = tells nothing.\n\n| mark | when | tells flight | tells a stop within 1 s |\n|---|---|---|---|", late.len(), late.iter().filter(|g| g.fly).count(), late.iter().filter(|g| g.dead1s).count())?;
    for (name, pick) in [
        ("`both`", (|m: Mark| m.both) as fn(Mark) -> f64),
        ("middle back / way", |m| m.mid_back),
        ("eaten best back / way", |m| m.back),
        ("air (high = flying)", |m| -m.air),
    ] {
        for (when, late_mark) in [("at the send", false), ("8 ms before the fill", true)] {
            let take = |g: &Got| if late_mark { g.late } else { g.at_send };
            let auc_of = |yes: &dyn Fn(&&Got) -> bool| {
                let v: Vec<(f64, bool)> = late
                    .iter()
                    .map(|g| (-take(g).map_or(f64::NAN, pick), yes(g)))
                    .collect();
                100.0 * stats::auc(&v)
            };
            writeln!(
                md,
                "| {name} | {when} | {:.0} | {:.0} |",
                auc_of(&fly),
                auc_of(&dead)
            )?;
        }
    }
    // is the 4 ms older mark only the age of the extreme?
    writeln!(md, "\n## Filled lots by `both` 4 ms older and the age of the extreme at the send (four grids, lots)\n\n| `both` 4 ms older | extreme | lots | stopped <= 1 s | in flight | R |\n|---|---|---|---|---|---|")?;
    for (low, low_name) in [(true, "under the border"), (false, "at or over")] {
        for (young, young_name) in [(true, "<= 4 ms old"), (false, "older")] {
            let lots: Vec<&Got> = got
                .iter()
                .filter(|g| {
                    g.filled
                        && g.older.is_some_and(|m| (m.both < flight::RULE_BOTH) == low)
                        && g.age.is_some_and(|a| (a <= 4) == young)
                })
                .collect();
            writeln!(
                md,
                "| {low_name} | {young_name} | {} | {} | {} | {:+.1} |",
                lots.len(),
                lots.iter().filter(|g| g.dead1s).count(),
                lots.iter().filter(|g| g.fly).count(),
                lots.iter().map(|g| g.r).sum::<f64>()
            )?;
        }
    }
    // the control: the same split from prints alone, and the events behind it
    writeln!(md, "\n## Filled lots: the same border on quotes and on prints, both 4 ms older (four grids)\n\n| mark | side | lots | stopped <= 1 s | coin-moments among the stopped | in flight | R |\n|---|---|---|---|---|---|---|")?;
    for (name, pick) in [
        (
            "quotes (`both` 4 ms older)",
            (|g: &Got| g.older.map(|m| m.both)) as fn(&Got) -> Option<f64>,
        ),
        ("prints alone", |g: &Got| g.print4),
    ] {
        for (low, side) in [(true, "left out"), (false, "kept")] {
            let lots: Vec<(&Order, &Got)> = all
                .iter()
                .zip(&got)
                .filter(|(_, g)| {
                    g.filled && pick(g).is_some_and(|v| (v < flight::RULE_BOTH) == low)
                })
                .collect();
            let mut moments: Vec<(&str, i64)> = lots
                .iter()
                .filter(|(_, g)| g.dead1s)
                .map(|(o, _)| (o.coin.as_str(), o.t_send / 10_000))
                .collect();
            moments.sort_unstable();
            moments.dedup();
            writeln!(
                md,
                "| {name} | {side} | {} | {} | {} | {} | {:+.1} |",
                lots.len(),
                lots.iter().filter(|(_, g)| g.dead1s).count(),
                moments.len(),
                lots.iter().filter(|(_, g)| g.fly).count(),
                lots.iter().map(|(_, g)| g.r).sum::<f64>()
            )?;
        }
    }
    let mut events: Vec<(&str, i64)> = all
        .iter()
        .zip(&got)
        .filter(|(_, g)| g.dead1s)
        .map(|(o, _)| (o.coin.as_str(), o.t_send / 10_000))
        .collect();
    events.sort_unstable();
    events.dedup();
    writeln!(md, "\nLots stopped within 1 s: {} over four grids, from {} different coin-moments (10 s apart).", got.iter().filter(|g| g.dead1s).count(), events.len())?;
    std::fs::write(out.join("live.md"), md)?;
    Ok(())
}
