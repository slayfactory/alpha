//! What the tables do not show: the named trade minute by minute on a contract that won or lost much, and the index of the
//! last hour of every contract. Printed only; no rule reads them.

use super::play::Event;
use super::sim::{Data, Tape, MIN};
use crate::notices::utc;
use std::fmt::Write as _;

/// a contract past this many dollars either way is opened minute by minute
pub const BIG: f64 = 50.0;

pub const MINUTES_HEAD: &str = "coin\tT_utc\tminute\tF\tindex\tlow_off_F_pct\thigh_off_F_pct\tlast_off_F_pct\tlast_off_index_pct\tsell_off_F_pct\tbuy_off_F_pct\tbeyond_sell_usd\tbeyond_buy_usd\tlong_open\tshort_open\n";

pub const INDEX_HEAD: &str = "coin\tT_utc\tminutes\tflat_minutes\tlongest_same_close\tlargest_minute_step_pct\tmove_over_the_hour_pct\n";

fn off(x: Option<f64>, from: f64) -> String {
    x.map_or_else(
        || "-".into(),
        |x| format!("{:+.2}", (x / from - 1.0) * 100.0),
    )
}

pub fn minutes(out: &mut String, e: &Event, tape: &[Tape]) {
    for m in tape {
        let _ = writeln!(
            out,
            "{}\t{}\t-{}\t{:.7}\t{:.7}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.0}\t{:.0}\t{:.3}\t{:.3}",
            e.coin,
            utc(e.end),
            m.k,
            m.f,
            m.index,
            off(m.low, m.f),
            off(m.high, m.f),
            off(m.last, m.f),
            off(m.last, m.index),
            off(m.up, m.f),
            off(m.dn, m.f),
            m.beyond_up,
            m.beyond_dn,
            m.open_long,
            m.open_short,
        );
    }
}

/// The index's minutes of `[T - 60 min, T)`: a frozen one shows as flat minutes and a long run of one close.
pub fn index(out: &mut String, e: &Event, d: &Data) {
    let from = d.index.partition_point(|b| b.t < e.end - 60 * MIN);
    let hour: Vec<_> = d
        .index
        .iter()
        .skip(from)
        .take_while(|b| b.t < e.end)
        .collect();
    let flat = hour.iter().filter(|b| b.h <= b.l).count();
    let (mut run, mut longest, mut step) = (1_u32, 1_u32, 0.0_f64);
    for w in hour.windows(2) {
        let [a, b] = w else { continue };
        run = if a.c.total_cmp(&b.c).is_eq() {
            run + 1
        } else {
            1
        };
        longest = longest.max(run);
        step = step.max((b.c / a.c - 1.0).abs() * 100.0);
    }
    let over = match (hour.first(), hour.last()) {
        (Some(a), Some(b)) => (b.c / a.o - 1.0) * 100.0,
        _ => 0.0,
    };
    let _ = writeln!(
        out,
        "{}\t{}\t{}\t{flat}\t{longest}\t{step:.2}\t{over:+.2}",
        e.coin,
        utc(e.end),
        hour.len()
    );
}
