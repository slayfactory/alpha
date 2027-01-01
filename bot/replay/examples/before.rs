//! TK-1129, В-407: what stood before each real send of a day. `before <store> <date> <replay table>`: for each row `s` of the
//! table of the live door, the prints of all coins of the store in the 1, 5 and 20 ms before the ms of the print that made the send, the others of
//! that ms (their order beside the trigger is not in the store), and the silence before it. Exchange's trade ms, not arrival.

use alpha_bot::types::Coin;
use alpha_bot_replay::tape;
use std::path::Path;

const DAY_MS: i64 = 86_400_000;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [store, date, table] = args.as_slice() else {
        anyhow::bail!("before <store> <date> <replay table>");
    };
    let store = Path::new(store);
    let day = tape::day_of(date, None)?;
    let (names, mut all) = (tape::coins(store)?, Vec::new());
    for name in &names {
        if let Some(c) = tape::load(store, name, Coin(0), day) {
            all.extend(c.prints.iter().map(|p| p.t_ms));
        }
    }
    all.sort_unstable();
    let from = |t: i64| all.partition_point(|&x| x < t);
    // the table of the bot's live door: `s`, coin, side, ms, ...
    let sends: Vec<i64> = std::fs::read_to_string(table)?
        .lines()
        .filter_map(|l| l.strip_prefix("s\t")?.split('\t').nth(2)?.parse().ok())
        .filter(|ms| ms / DAY_MS == day)
        .collect();
    let mut cols: [Vec<i64>; 5] = Default::default();
    let mut none = 0;
    for &t in &sends {
        let (at, past) = (from(t), from(t + 1));
        none += usize::from(at == past);
        for (col, ms) in cols.iter_mut().zip([1, 5, 20]) {
            col.push((at - from(t - ms)) as i64);
        }
        cols[3].push((past - at) as i64 - 1);
        cols[4].push(t - all.get(at.wrapping_sub(1)).copied().unwrap_or(0));
    }
    println!(
        "{date}: {} coins, {} prints, {} sends, of them with no print at their ms {none}",
        names.len(),
        all.len(),
        sends.len()
    );
    let heads = [
        "prints in the 1 ms before",
        "prints in the 5 ms before",
        "prints in the 20 ms before",
        "others of the trigger's ms",
        "ms since the print before its ms",
    ];
    for (head, col) in heads.iter().zip(cols.iter_mut()) {
        col.sort_unstable();
        let q = |p: usize| {
            col.get((col.len().max(1) - 1) * p / 100)
                .copied()
                .unwrap_or(0)
        };
        let all: Vec<String> = col.iter().map(i64::to_string).collect();
        println!(
            "{head}: p10 {} p50 {} p90 {} max {} | {}",
            q(10),
            q(50),
            q(90),
            q(100),
            all.join(" ")
        );
    }
    Ok(())
}
