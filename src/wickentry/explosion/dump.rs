//! The tape of one coin between two times, for the chart and the hand checks: every print (`bucket_ms` 0) or the bars of a bucket.

use crate::wickentry::newhighs::event::{Tape, DAY_MS};
use crate::wickentry::newhighs::events::load;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::CoinTape;
use anyhow::Result;
use std::fmt::Write as _;
use std::path::PathBuf;

#[derive(clap::Args, Debug)]
pub struct DumpArgs {
    /// the tick store
    #[arg(long)]
    pub root: PathBuf,
    #[arg(long)]
    pub sym: String,
    #[arg(long)]
    pub from_ms: i64,
    #[arg(long)]
    pub to_ms: i64,
    #[arg(long, default_value_t = 1_000)]
    pub bucket_ms: i64,
    #[arg(long)]
    pub out: PathBuf,
}

/// `t open high low close` of every bucket with a print; a bucket of 0 gives `t price aggressor_sells` of every print.
fn text(tape: &Tape, (from, to): (i64, i64), bucket: i64) -> String {
    let start = tape.at_or_after(from);
    let end = tape.at_or_after(to);
    if bucket <= 0 {
        let mut out = String::from("t_ms\tprice\taggressor_sells\n");
        for k in start..end {
            let _ = writeln!(
                out,
                "{}\t{}\t{}",
                tape.time(k),
                f64_from_i64(tape.price(k)) / 1e8,
                u8::from(tape.bm.get(k) == Some(&true))
            );
        }
        return out;
    }
    let mut out = String::from("t_ms\topen\thigh\tlow\tclose\n");
    let mut k = start;
    while k < end {
        let b = tape.time(k).div_euclid(bucket);
        let open = tape.price(k);
        let (mut hi, mut lo, mut close) = (open, open, open);
        while k < end && tape.time(k).div_euclid(bucket) == b {
            close = tape.price(k);
            hi = hi.max(close);
            lo = lo.min(close);
            k += 1;
        }
        let px = |p: i64| f64_from_i64(p) / 1e8;
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}",
            b * bucket,
            px(open),
            px(hi),
            px(lo),
            px(close)
        );
    }
    out
}

pub fn run(a: &DumpArgs) -> Result<()> {
    let (first, last) = (a.from_ms.div_euclid(DAY_MS), a.to_ms.div_euclid(DAY_MS));
    let mut tape = CoinTape::with_last_day(&a.root, &a.sym, last);
    let days: Vec<i64> = (first..=last).collect();
    let (win, _) = load(&mut tape, &days);
    std::fs::write(&a.out, text(&win, (a.from_ms, a.to_ms), a.bucket_ms))?;
    Ok(())
}
