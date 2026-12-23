//! What the blind counts and the reading share: orders, lots and the marks of their events. No money here: `read.rs` opens `money.tsv` itself.

use super::table::{get, text, Table};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::Path;

pub const DAY_MS: i64 = 86_400_000;
/// 1 October 2026, the first day of the blocks.
pub const FIRST_DAY: i64 = 20_727;
pub const BLOCKS: usize = 27;
/// Grids of the one sample.
pub const GRIDS: f64 = 4.0;
/// `both` under against above this.
pub const HALF: f64 = 0.5;

#[derive(Clone, Debug, Default)]
pub struct Mark {
    pub listed: bool,
    pub no_file: bool,
    pub bad_ref: bool,
    pub holed: u32,
    pub minutes: u32,
    pub holed_blow: bool,
    pub silent: bool,
    pub both: Option<f64>,
    pub both_known: [Option<f64>; 2],
    pub own_move: Option<f64>,
    pub gap: [Option<f64>; 3],
    pub standing: [Option<f64>; 3],
    pub ratio_40: Option<f64>,
    pub known_px: Option<f64>,
    pub age_ms: Option<i64>,
    pub half_bn: Option<i64>,
    pub half_by: Option<i64>,
    pub u: Option<i64>,
}

impl Mark {
    /// In the test: Bybit has the contract, the vendor its hours, no minute holed, and Bybit printed.
    #[must_use]
    pub fn clean(&self) -> bool {
        self.listed && !self.no_file && self.holed == 0 && !self.silent && !self.bad_ref
    }

    #[must_use]
    pub fn gap_less(&self, i: usize) -> Option<f64> {
        Some(self.gap.get(i).copied().flatten()? - self.standing.get(i).copied().flatten()?)
    }
}

#[derive(Clone, Debug)]
pub struct Order {
    pub event: usize,
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    /// the ms the order arrived
    pub at: i64,
    pub gone: i64,
    pub filled: bool,
    pub fine: bool,
    pub blow_pct: f64,
}

#[derive(Clone, Debug)]
pub struct Lot {
    pub order: usize,
    pub grid: u32,
    pub t_in: i64,
    pub t_out: i64,
    pub fine: bool,
    pub p_in: f64,
    pub job: String,
    pub pos: String,
}

#[derive(Debug)]
pub struct Data {
    pub orders: Vec<Order>,
    pub lots: Vec<Lot>,
    pub marks: HashMap<usize, Mark>,
    /// (t_blow, t_send) of each event
    pub events: HashMap<usize, (i64, i64)>,
}

impl Data {
    pub fn mark(&self, order: usize) -> Option<&Mark> {
        self.marks.get(&self.orders.get(order)?.event)
    }

    /// T of the order.
    pub fn send(&self, order: usize) -> i64 {
        self.orders
            .get(order)
            .and_then(|o| self.events.get(&o.event))
            .map_or(0, |e| e.1)
    }
}

#[must_use]
pub fn block(t: i64) -> usize {
    usize::try_from((t.div_euclid(DAY_MS) - FIRST_DAY) / 3)
        .unwrap_or(0)
        .min(BLOCKS - 1)
}

#[must_use]
pub fn month(t: i64) -> u32 {
    let d = t.div_euclid(DAY_MS);
    if d < FIRST_DAY + 31 {
        10
    } else if d < FIRST_DAY + 61 {
        11
    } else {
        12
    }
}

fn some<T: std::str::FromStr>(s: &str) -> Option<T> {
    s.parse().ok()
}

fn marks(path: &Path) -> Result<HashMap<usize, Mark>> {
    let t = Table::read(path)?;
    let names = [
        "event",
        "listed",
        "no_file",
        "bad_ref",
        "holed",
        "minutes",
        "holed_blow",
        "silent",
        "both",
        "both_known_40",
        "both_known_70",
        "own_move",
        "gap_0",
        "gap_40",
        "gap_70",
        "standing_0",
        "standing_40",
        "standing_70",
        "ratio_40",
        "known_px",
        "age_ms",
        "half_bn_ms",
        "half_by_ms",
        "u_ms",
    ];
    let at = t.places(names)?;
    let mut out = HashMap::new();
    for r in &t.rows {
        let mut f = [""; 24];
        for (slot, &i) in f.iter_mut().zip(&at) {
            *slot = text(r, i)?;
        }
        let [event, listed, no_file, bad_ref, holed, minutes, holed_blow, silent, both, k40, k70, own, g0, g1, g2, s0, s1, s2, ratio, known, age, hb, hy, u] =
            f;
        out.insert(
            event.parse().context("event")?,
            Mark {
                listed: listed == "1",
                no_file: no_file == "1",
                bad_ref: bad_ref == "1",
                holed: holed.parse()?,
                minutes: minutes.parse()?,
                holed_blow: holed_blow == "1",
                silent: silent == "1",
                both: some(both),
                both_known: [some(k40), some(k70)],
                own_move: some(own),
                gap: [some(g0), some(g1), some(g2)],
                standing: [some(s0), some(s1), some(s2)],
                ratio_40: some(ratio),
                known_px: some(known),
                age_ms: some(age),
                half_bn: some(hb),
                half_by: some(hy),
                u: some(u),
            },
        );
    }
    Ok(out)
}

pub fn load(dir: &Path, marks_file: &Path) -> Result<Data> {
    let t = Table::read(&dir.join("events.tsv"))?;
    let [event, t_blow, t_send] = t.places(["event", "t_blow_ms", "t_send_ms"])?;
    let mut events = HashMap::new();
    for r in &t.rows {
        events.insert(get(r, event)?, (get(r, t_blow)?, get(r, t_send)?));
    }
    let t = Table::read(&dir.join("orders.tsv"))?;
    let [event, grid, coin, sd, at, gone_ms, gone, fine, blow_pct] = t.places([
        "event",
        "grid",
        "coin",
        "sd",
        "t_order_ms",
        "t_gone_ms",
        "gone",
        "fine",
        "blow_pct",
    ])?;
    let mut orders = Vec::new();
    for r in &t.rows {
        orders.push(Order {
            event: get(r, event)?,
            grid: get(r, grid)?,
            coin: text(r, coin)?.into(),
            sd: get(r, sd)?,
            at: get(r, at)?,
            gone: get(r, gone_ms)?,
            filled: text(r, gone)? == "filled",
            fine: text(r, fine)? == "1",
            blow_pct: get(r, blow_pct)?,
        });
    }
    let t = Table::read(&dir.join("lots.tsv"))?;
    let [order, grid, t_in, t_out, fine, p_in, job, pos] = t.places([
        "order", "grid", "t_in_ms", "t_out_ms", "fine", "p_in", "job", "pos",
    ])?;
    let mut lots = Vec::new();
    for r in &t.rows {
        lots.push(Lot {
            order: get(r, order)?,
            grid: get(r, grid)?,
            t_in: get(r, t_in)?,
            t_out: get(r, t_out)?,
            fine: text(r, fine)? == "1",
            p_in: get(r, p_in)?,
            job: text(r, job)?.into(),
            pos: text(r, pos)?.into(),
        });
    }
    Ok(Data {
        orders,
        lots,
        marks: marks(marks_file)?,
        events,
    })
}
