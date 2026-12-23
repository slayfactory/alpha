//! Gate a: the filled orders of E0 against the engine's plain post-only cell (coin, side, ms of the order), every difference with what the other side has at that blow.

use super::events::Event;
use super::tsv;
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// One order of my walk at the engine's threshold.
pub struct Mine {
    pub sym: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_order: i64,
    pub why: &'static str,
}

struct Order {
    t_blow: i64,
    t_order: i64,
    why: String,
}

type ByCoin = BTreeMap<(String, i8), Vec<Order>>;

fn filled(m: &ByCoin) -> BTreeSet<(String, i8, i64)> {
    m.iter()
        .flat_map(|((s, sd), v)| {
            v.iter()
                .filter(|o| o.why == "filled")
                .map(move |o| (s.clone(), *sd, o.t_order))
        })
        .collect()
}

/// What `other` has for a blow: the order of the same blow time, else nothing.
fn at(other: &ByCoin, sym: &str, sd: i8, t_blow: i64) -> String {
    let Some(v) = other.get(&(sym.to_string(), sd)) else {
        return "no order of the coin".into();
    };
    if let Some(o) = v.iter().find(|o| o.t_blow == t_blow) {
        return format!("same blow, {} at {}", o.why, o.t_order);
    }
    match v.iter().find(|o| (o.t_blow - t_blow).abs() <= 60_000) {
        Some(o) => format!(
            "a blow {} ms away, {} at {}",
            o.t_blow - t_blow,
            o.why,
            o.t_order
        ),
        None => "no blow within 60 s".into(),
    }
}

/// `(label, only the engine's, only mine, in both)`; the differences as rows.
fn diff(
    label: &str,
    engine: &ByCoin,
    mine: &ByCoin,
    on_list: &BTreeSet<String>,
    rows: &mut String,
) -> String {
    let (e, m) = (filled(engine), filled(mine));
    let both = e.intersection(&m).count();
    let blow_of = |book: &ByCoin, s: &str, sd: i8, t: i64| {
        book.get(&(s.to_string(), sd))
            .and_then(|v| v.iter().find(|o| o.t_order == t))
            .map_or(0, |o| o.t_blow)
    };
    for (who, set, book, other) in [
        ("engine", &e - &m, engine, mine),
        ("mine", &m - &e, mine, engine),
    ] {
        for (s, sd, t) in set {
            let tb = blow_of(book, &s, sd, t);
            rows.push_str(&format!(
                "{label}\t{who}\t{s}\t{sd}\t{tb}\t{t}\t{}\t{}\n",
                u8::from(on_list.contains(&s)),
                at(other, &s, sd, tb)
            ));
        }
    }
    format!(
        "{label}: engine filled {}, mine filled {}, same {both}, only the engine's {}, only mine {} (of them on the engine's coins {})",
        e.len(),
        m.len(),
        e.len() - both,
        m.len() - both,
        (&m - &e).iter().filter(|x| on_list.contains(&x.0)).count()
    )
}

/// The engine's rows of `cell` on grid 0.
fn engine_orders(path: &Path, cell: u32) -> Result<ByCoin> {
    let t = tsv::read(path)?;
    t.require(&[
        "cell",
        "phase",
        "coin",
        "sd",
        "t_blow_ms",
        "t_order_ms",
        "gone",
    ])?;
    let mut out = ByCoin::new();
    for r in t.rows() {
        if r.i("cell") != i64::from(cell) || r.i("phase") != 0 {
            continue;
        }
        let sd = i8::try_from(r.i("sd")).unwrap_or(0);
        out.entry((r.str("coin").to_string(), sd))
            .or_default()
            .push(Order {
                t_blow: r.i("t_blow_ms"),
                t_order: r.i("t_order_ms"),
                why: r.str("gone").to_string(),
            });
    }
    Ok(out)
}

pub fn run(
    path: &Path,
    cell: u32,
    (mine, events): (&[Mine], &[Event]),
    on_list: &BTreeSet<String>,
    out: &Path,
) -> Result<()> {
    let engine = engine_orders(path, cell)?;
    // the same threshold as the engine: the check of the walk
    let mut same = ByCoin::new();
    for m in mine {
        same.entry((m.sym.clone(), m.sd)).or_default().push(Order {
            t_blow: m.t_blow,
            t_order: m.t_order,
            why: m.why.to_string(),
        });
    }
    // the events of the table (the object)
    let mut table = ByCoin::new();
    for e in events {
        let o = &e.e0;
        table.entry((e.sym.clone(), e.sd)).or_default().push(Order {
            t_blow: e.t_blow,
            t_order: o.t_order,
            why: o.why.word().to_string(),
        });
    }
    let mut rows =
        String::from("check\tonly\tsym\tsd\tt_blow_ms\tt_order_ms\ton_list\tother_side\n");
    let a = diff("blow of 5 %", &engine, &same, on_list, &mut rows);
    let b = diff(
        "event table, 5 % or more",
        &engine,
        &table,
        on_list,
        &mut rows,
    );
    std::fs::write(out.join("repro.tsv"), rows)?;
    std::fs::write(out.join("repro-counts.txt"), format!("{a}\n{b}\n"))?;
    println!("{a}\n{b}");
    Ok(())
}
