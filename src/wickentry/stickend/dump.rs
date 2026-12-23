//! `stick-end dump`: the prints of the tick store themselves (no merging, no thinning), to hold a stick's table beside the tape.

use std::path::PathBuf;

use anyhow::Result;

use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::events::load;
use crate::wickwalk::tape::CoinTape;

#[derive(clap::Args, Debug)]
pub struct DumpArgs {
    #[arg(long)]
    pub root: PathBuf,
    #[arg(long)]
    pub coin: String,
    /// ms
    #[arg(long)]
    pub from: i64,
    #[arg(long)]
    pub to: i64,
}

pub fn run(a: &DumpArgs) -> Result<()> {
    let day = a.from.div_euclid(DAY_MS);
    let mut tape = CoinTape::with_last_day(&a.root, &a.coin, a.to.div_euclid(DAY_MS));
    let (win, _) = load(&mut tape, &[day, a.to.div_euclid(DAY_MS).max(day)]);
    for k in win.at_or_after(a.from)..win.len() {
        let t = win.time(k);
        if t > a.to {
            break;
        }
        println!(
            "{t}\t{}\t{}\t{:.2}",
            win.price(k),
            u8::from(win.bm.get(k).copied().unwrap_or(false)),
            win.v.get(k).copied().unwrap_or(0.0)
        );
    }
    Ok(())
}
