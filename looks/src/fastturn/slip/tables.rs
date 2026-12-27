//! The slip and its three parts (item 1), the calibration of the walk, the marks known at the send by thirds (item 2).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result};

use super::read::{Read, MARKS};
use crate::fastturn::load::{Cases, Meta};
use crate::fastturn::money::{count, in_set, SETS};
use crate::fastturn::push::{group, thirds};
use crate::riskset::lots::Lot;

/// Maker and taker fee, a share of the size.
pub const MAKER: f64 = 1.4e-4;
pub const TAKER: f64 = 3.5e-4;
/// The coins the page names.
const NAMED: [&str; 5] = ["SIRENUSDT", "RAVEUSDT", "POWERUSDT", "IRYSUSDT", "AGTUSDT"];

/// The net a lot would have had at the stop's price, fees as the engine charges them.
pub fn planned(l: &Lot) -> f64 {
    l.sign() * (l.stop_px / l.p_in - 1.0) - MAKER - TAKER * l.stop_px / l.p_in
}

/// (total, jump, way, book) shares of the size; negative = lost beyond the stop.
pub fn parts(l: &Lot, m: &Meta, r: &Read) -> (f64, f64, f64, f64) {
    let total = l.net - planned(l);
    let jump = r.cross.map_or(0.0, |c| l.sign() * (c - l.stop_px) / l.p_in);
    let book = l.net - m.tape / l.size;
    (total, jump, total - jump - book, book)
}

fn stopped(c: &Cases, i: usize) -> bool {
    c.meta.get(i).is_some_and(|m| m.how == 4)
}

fn time_bin(ms: i64) -> &'static str {
    match ms {
        ..4 => "a <4ms",
        4..10 => "b 4-10ms",
        10..100 => "c 10-100ms",
        100..1000 => "d 0.1-1s",
        _ => "e 1s+",
    }
}

fn width_bin(pct: f64) -> &'static str {
    if pct < 1.0 {
        "a <1%"
    } else if pct < 1.5 {
        "b 1-1.5%"
    } else if pct < 2.5 {
        "c 1.5-2.5%"
    } else {
        "d 2.5%+"
    }
}

pub fn slip(c: &Cases, read: &[Read]) -> String {
    let mut out = String::from(
        "set\tby\tvalue\tlots\tstopped\tslip_usd\tjump_usd\tway_usd\tbook_usd\tslip_pct\tjump_pct\tway_pct\tbook_pct\tbeyond_5usd\tnet_usd\n",
    );
    for &(set, set_name) in &SETS {
        let mut groups: BTreeMap<(&str, String), Vec<usize>> = BTreeMap::new();
        for (i, (l, r)) in c.lots.iter().zip(read).enumerate() {
            if !in_set(c, i, set) {
                continue;
            }
            let mut add = |by: &'static str, v: String| groups.entry((by, v)).or_default().push(i);
            add("all", "all".to_string());
            if NAMED.contains(&l.coin.as_str()) {
                add("coin", l.coin.clone());
            }
            add("side", if l.sd > 0 { "long" } else { "short" }.to_string());
            if stopped(c, i) {
                add("fill_to_stop", time_bin(r.cross_t - l.t_in).to_string());
                add("stop_width", width_bin(l.stop_share() * 100.0).to_string());
            }
        }
        for ((by, value), lots) in groups {
            let mut usd = [0.0; 4];
            let mut pct = [0.0; 4];
            let (mut stops, mut beyond, mut net) = (0usize, 0.0, 0.0);
            for &i in &lots {
                let (Some(l), Some(m), Some(r)) = (c.lots.get(i), c.meta.get(i), read.get(i))
                else {
                    continue;
                };
                net += l.size * l.net;
                beyond += (l.size * l.net + 5.0).min(0.0);
                if m.how != 4 {
                    continue;
                }
                stops += 1;
                let p = parts(l, m, r);
                for (k, x) in [p.0, p.1, p.2, p.3].iter().enumerate() {
                    if let (Some(u), Some(v)) = (usd.get_mut(k), pct.get_mut(k)) {
                        *u += x * l.size;
                        *v += x * 100.0;
                    }
                }
            }
            let _ = write!(
                out,
                "{set_name}\t{by}\t{value}\t{:.2}\t{:.2}",
                count(lots.len()) / 4.0,
                count(stops) / 4.0
            );
            for x in usd {
                let _ = write!(out, "\t{:.1}", x / 4.0);
            }
            for x in pct {
                let _ = write!(out, "\t{:.3}", x / count(stops.max(1)));
            }
            let _ = writeln!(out, "\t{:.1}\t{:.1}", beyond / 4.0, net / 4.0);
        }
    }
    out
}

/// The walk's sale at 4 ms against the stored one, and how many stopped lots have a sale.
pub fn calibration(c: &Cases, read: &[Read]) -> String {
    let (mut stops, mut with, mut sold, mut off, mut sum, mut unc) = (0, 0, 0, 0, 0.0, 0);
    for (i, (l, r)) in c.lots.iter().zip(read).enumerate() {
        if !stopped(c, i) || c.meta.get(i).is_some_and(|m| m.broken) {
            continue;
        }
        stops += 1;
        unc += u32::from(r.trigger.is_none());
        with += u32::from(r.sales[2].is_some());
        sold += u32::from(r.sales[6].is_some());
        if let Some(d) = r.walk_match {
            off += u32::from(d.abs() > 1e-6);
            sum += d * l.size;
        }
    }
    format!(
        "stopped_lots\t{stops}\nno_crossing_print\t{unc}\nwith_sale_4ms\t{with}\nwith_sale_2008ms\t{sold}\nsale4_differs_from_stored_book_net\t{off}\nsum_of_difference_usd_four_grids\t{sum:.3}\n"
    )
}

/// What the levers carry from the seen days: the thirds of each mark, the mean jump of each third, the jump of half the stop
/// and the spread at the trigger (their upper thirds).
#[derive(Default)]
pub struct Borders {
    pub marks: BTreeMap<String, (f64, f64)>,
    pub jumps: BTreeMap<String, [f64; 3]>,
    pub half: f64,
    pub spread: f64,
}

fn stops_of(c: &Cases) -> impl Iterator<Item = usize> + '_ {
    (0..c.lots.len()).filter(|&i| stopped(c, i) && c.meta.get(i).is_some_and(|m| !m.broken))
}

pub fn borders(c: &Cases, read: &[Read]) -> Borders {
    let mut out = Borders::default();
    for (k, name) in MARKS.iter().enumerate() {
        let v: Vec<f64> = (0..c.lots.len())
            .filter(|&i| c.meta.get(i).is_some_and(|m| !m.broken))
            .filter_map(|i| read.get(i)?.marks.get(k).copied().flatten())
            .collect();
        let edge = thirds(v);
        out.marks.insert((*name).to_string(), edge);
        let mut sums = [(0.0, 0usize); 3];
        for i in stops_of(c) {
            let (Some(l), Some(m), Some(r)) = (c.lots.get(i), c.meta.get(i), read.get(i)) else {
                continue;
            };
            let g = group(r.marks.get(k).copied().flatten(), edge);
            if let Some(s) = sums.get_mut(g) {
                s.0 += -parts(l, m, r).1;
                s.1 += 1;
            }
        }
        out.jumps
            .insert((*name).to_string(), sums.map(|(s, n)| s / count(n.max(1))));
    }
    out.half = thirds(read.iter().filter_map(|r| r.half.map(|h| h.1)).collect()).1;
    out
}

/// The spread's border of the seen days, set where this run made the borders itself.
pub fn with_spread(c: &Cases, read: &[Read], mut b: Borders, own: bool) -> Borders {
    if own {
        b.spread = thirds(stops_of(c).filter_map(|i| read.get(i)?.spread).collect()).1;
    }
    b
}

pub fn borders_text(b: &Borders) -> String {
    let mut out = String::from("mark\tlow\thigh\tjump_low\tjump_mid\tjump_high\n");
    for (name, (lo, hi)) in &b.marks {
        let j = b.jumps.get(name).copied().unwrap_or_default();
        let _ = writeln!(out, "{name}\t{lo}\t{hi}\t{}\t{}\t{}", j[0], j[1], j[2]);
    }
    let _ = writeln!(out, "half_jump\t0\t{}\t0\t0\t0", b.half);
    let _ = writeln!(out, "spread\t0\t{}\t0\t0\t0", b.spread);
    out
}

pub fn borders_read(path: &Path) -> Result<Borders> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Borders::default();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, lo, hi, j0, j1, j2] = f.as_slice() else {
            anyhow::bail!("a border line of {} fields", f.len());
        };
        let (lo, hi): (f64, f64) = (lo.parse()?, hi.parse()?);
        match *name {
            "half_jump" => out.half = hi,
            "spread" => out.spread = hi,
            _ => {
                out.marks.insert((*name).to_string(), (lo, hi));
                out.jumps
                    .insert((*name).to_string(), [j0.parse()?, j1.parse()?, j2.parse()?]);
            }
        }
    }
    Ok(out)
}

const THIRDS: [&str; 4] = ["low", "mid", "high", "none"];

pub fn marks(c: &Cases, read: &[Read], b: &Borders) -> String {
    let mut out = String::from(
        "set\tmark\tthird\tborder_low\tborder_high\tlots\tstopped_pct\tjump_pct\tslip_pct\tslip_usd\tnet_usd\n",
    );
    for &(set, set_name) in &SETS {
        for (k, name) in MARKS.iter().enumerate() {
            let Some(&edge) = b.marks.get(*name) else {
                continue;
            };
            for (g, third) in THIRDS.iter().enumerate() {
                let (mut lots, mut stops) = (0usize, 0usize);
                let (mut jump, mut slip, mut usd, mut net) = (0.0, 0.0, 0.0, 0.0);
                for (i, r) in read.iter().enumerate() {
                    if !in_set(c, i, set) || group(r.marks.get(k).copied().flatten(), edge) != g {
                        continue;
                    }
                    let (Some(l), Some(m)) = (c.lots.get(i), c.meta.get(i)) else {
                        continue;
                    };
                    lots += 1;
                    net += l.size * l.net;
                    if m.how == 4 {
                        stops += 1;
                        let p = parts(l, m, r);
                        jump += p.1 * 100.0;
                        slip += p.0 * 100.0;
                        usd += p.0 * l.size;
                    }
                }
                let _ = writeln!(
                    out,
                    "{set_name}\t{name}\t{third}\t{}\t{}\t{:.2}\t{:.1}\t{:.3}\t{:.3}\t{:.1}\t{:.1}",
                    edge.0,
                    edge.1,
                    count(lots) / 4.0,
                    100.0 * count(stops) / count(lots.max(1)),
                    jump / count(stops.max(1)),
                    slip / count(stops.max(1)),
                    usd / 4.0,
                    net / 4.0
                );
            }
        }
    }
    out
}
