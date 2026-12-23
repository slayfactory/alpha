//! `other blind` (PS-1517 «Blind first»): events by kind and month, holed, silent, not knowable, lots filled later than 44 ms, the clocks by day and the
//! floor of the test. Counts only: no $ and no R is opened.

use super::data::{block, load, month, Data, Lot, Mark, GRIDS, HALF};
use super::table::write;
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// The age of Bybit's news at the robot plus our own way.
pub const CANCEL_MS: i64 = 44;
/// The floor of the test (PS-1517): lots a grid, coins, blocks in the smaller group.
const FLOOR: (f64, usize, usize) = (100.0, 15, 10);

#[derive(clap::Args, Debug)]
pub struct Args {
    /// the output of `other events`
    #[arg(long)]
    pub dir: PathBuf,
    #[arg(long)]
    pub marks: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

/// The columns of one count row: the classes of the marks.
const CLASSES: [&str; 8] = [
    "all",
    "not_listed",
    "vendor_no_file",
    "holed",
    "silent",
    "not_knowable_40",
    "not_knowable_70",
    "in_test",
];

fn classes(m: &Mark) -> [bool; 8] {
    let listed = m.listed;
    [
        true,
        !listed,
        listed && m.no_file,
        listed && !m.no_file && m.holed > 0,
        listed && !m.no_file && m.silent,
        listed && !m.silent && m.both_known[0].is_none(),
        listed && !m.silent && m.both_known[1].is_none(),
        m.clean() && m.both.is_some(),
    ]
}

/// (months all / 10 / 11 / 12) x (kinds all / fall / rise) keys of one row.
fn keys(sd: i8, t: i64) -> Vec<(String, &'static str)> {
    let kind = if sd > 0 { "fall" } else { "rise" };
    let m = month(t).to_string();
    vec![
        ("all".into(), "all"),
        ("all".into(), kind),
        (m.clone(), "all"),
        (m, kind),
    ]
}

type Counts = BTreeMap<(String, &'static str), [f64; 8]>;

fn add(c: &mut Counts, sd: i8, t: i64, m: &Mark, weight: f64) {
    let is = classes(m);
    for k in keys(sd, t) {
        let row = c.entry(k).or_default();
        for (v, on) in row.iter_mut().zip(is) {
            if on {
                *v += weight;
            }
        }
    }
}

fn rows(name: &str, c: &Counts, out: &mut Vec<String>) {
    for ((m, kind), v) in c {
        let cells: Vec<String> = v.iter().map(|x| format!("{x:.2}")).collect();
        out.push(format!("{name}\t{m}\t{kind}\t{}", cells.join("\t")));
    }
}

/// The two groups of the test on the fine step, over the lots in it.
fn floor(d: &Data, lots: &[&Lot]) -> Vec<String> {
    let mut group: [(f64, BTreeSet<&str>, BTreeSet<usize>); 2] = Default::default();
    for l in lots {
        let Some((o, m)) = d.orders.get(l.order).zip(d.mark(l.order)) else {
            continue;
        };
        let (true, Some(both)) = (l.fine && m.clean(), m.both) else {
            continue;
        };
        let g = usize::from(both >= HALF);
        if let Some(g) = group.get_mut(g) {
            g.0 += 1.0 / GRIDS;
            g.1.insert(o.coin.as_str());
            g.2.insert(block(l.t_in));
        }
    }
    let [under, over] = &group;
    let small = if under.0 <= over.0 { under } else { over };
    let met = small.0 >= FLOOR.0 && small.1.len() >= FLOOR.1 && small.2.len() >= FLOOR.2;
    let mut out: Vec<String> = [("both_under_half", under), ("both_half_and_more", over)]
        .iter()
        .map(|(n, g)| format!("{n}\t{:.2}\t{}\t{}", g.0, g.1.len(), g.2.len()))
        .collect();
    out.push(format!(
        "floor\t{}\tsmaller group {:.2} lots a grid, {} coins, {} blocks (floor {} / {} / {})",
        if met { "met" } else { "not met" },
        small.0,
        small.1.len(),
        small.2.len(),
        FLOOR.0,
        FLOOR.1,
        FLOOR.2
    ));
    out
}

/// The day's median of (Bybit passes half) - (Binance passes half) over the events where it is under 30 ms.
#[must_use]
pub fn clocks(d: &Data) -> BTreeMap<i64, (i64, usize)> {
    let mut by_day: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for (id, m) in &d.marks {
        let (Some(b), Some(y)) = (m.half_bn, m.half_by) else {
            continue;
        };
        if (y - b).abs() < 30 {
            let day = d
                .events
                .get(id)
                .map_or(0, |e| e.0.div_euclid(super::data::DAY_MS));
            by_day.entry(day).or_default().push(y - b);
        }
    }
    by_day
        .into_iter()
        .map(|(day, mut v)| {
            v.sort_unstable();
            (day, (v.get(v.len() / 2).copied().unwrap_or(0), v.len()))
        })
        .collect()
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let d = load(&a.dir, &a.marks)?;
    let (mut events, mut orders, mut fine_orders) = (Counts::new(), Counts::new(), Counts::new());
    let (mut lots, mut fine_lots) = (Counts::new(), Counts::new());
    let mut seen = BTreeSet::new();
    for o in &d.orders {
        let Some(m) = d.marks.get(&o.event) else {
            continue;
        };
        let t = d.events.get(&o.event).map_or(o.at, |e| e.0);
        if seen.insert(o.event) {
            add(&mut events, o.sd, t, m, 1.0);
        }
        add(&mut orders, o.sd, t, m, 1.0 / GRIDS);
        if o.fine {
            add(&mut fine_orders, o.sd, t, m, 1.0 / GRIDS);
        }
    }
    for l in &d.lots {
        let Some((o, m)) = d.orders.get(l.order).zip(d.mark(l.order)) else {
            continue;
        };
        add(&mut lots, o.sd, l.t_in, m, 1.0 / GRIDS);
        if l.fine {
            add(&mut fine_lots, o.sd, l.t_in, m, 1.0 / GRIDS);
        }
    }
    let head = format!("what\tmonth\tkind\t{}", CLASSES.join("\t"));
    let mut out = Vec::new();
    rows("events", &events, &mut out);
    rows("orders_a_grid", &orders, &mut out);
    rows("orders_fine_a_grid", &fine_orders, &mut out);
    rows("lots_a_grid", &lots, &mut out);
    rows("lots_fine_a_grid", &fine_lots, &mut out);
    write(&a.out.join("blind-counts.tsv"), &head, &out)?;

    let mut late = Vec::new();
    for (name, fine) in [("all", false), ("fine", true)] {
        let of = || d.lots.iter().filter(move |l| !fine || l.fine);
        let n = of().count() as f64 / GRIDS;
        let over = of()
            .filter(|l| l.t_in - d.send(l.order) > CANCEL_MS)
            .count() as f64
            / GRIDS;
        late.push(format!("{name}\t{n:.2}\t{over:.2}"));
    }
    write(
        &a.out.join("blind-late.tsv"),
        "book\tlots_a_grid\tfilled_over_44ms_after_send",
        &late,
    )?;
    let lots: Vec<&Lot> = d.lots.iter().collect();
    write(
        &a.out.join("blind-floor.tsv"),
        "group\tlots_a_grid\tcoins\tblocks",
        &floor(&d, &lots),
    )?;
    let clock: Vec<String> = clocks(&d)
        .iter()
        .map(|(day, (med, n))| format!("{day}\t{med}\t{n}"))
        .collect();
    write(
        &a.out.join("blind-clocks.tsv"),
        "day\tmedian_ms\tevents_under_30ms",
        &clock,
    )?;

    // the holes (PS-1516): the share of holed minutes of the windows and of the events whose blow minutes are holed
    let listed: Vec<&Mark> = d.marks.values().filter(|m| m.listed).collect();
    let minutes: u64 = listed.iter().map(|m| u64::from(m.minutes)).sum();
    let holed: u64 = listed.iter().map(|m| u64::from(m.holed)).sum();
    let blow = listed.iter().filter(|m| m.holed_blow).count();
    let ages = {
        let mut v: Vec<i64> = listed.iter().filter_map(|m| m.age_ms).collect();
        v.sort_unstable();
        [0.5, 0.9, 0.99].map(|q| {
            v.get((q * (v.len().saturating_sub(1)) as f64) as usize)
                .copied()
                .unwrap_or(-1)
        })
    };
    let lines = vec![format!(
        "events_listed\t{}\nminutes_held\t{minutes}\nminutes_holed\t{holed}\nshare_holed\t{:.4}\nevents_blow_minute_holed\t{blow}\nshare_events_blow_holed\t{:.4}\nbad_ref\t{}\nage_of_last_bybit_print_ms_p50_p90_p99\t{ages:?}",
        listed.len(),
        holed as f64 / minutes.max(1) as f64,
        blow as f64 / listed.len().max(1) as f64,
        listed.iter().filter(|m| m.bad_ref).count()
    )];
    write(&a.out.join("blind-holes.tsv"), "what\tvalue", &lines)?;
    for f in ["blind-counts", "blind-late", "blind-floor", "blind-holes"] {
        println!(
            "== {f}\n{}",
            std::fs::read_to_string(a.out.join(format!("{f}.tsv")))?
        );
    }
    Ok(())
}
