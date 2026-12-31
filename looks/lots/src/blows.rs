//! The blow of every sent order, from the engine's order lists (`<dir>/sn/p<grid>/blow-orders.tsv`): a lot's stop is a quarter
//! of it, at most 5 %, and it is known at the send. Read by the rows with `beside=`.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use anyhow::{ensure, Context, Result};

use crate::roads::GRIDS;
use crate::table::{Lot, Stream};

/// (a stick, grid, coin, side, send ms)
pub type Key = (bool, u32, String, i8, i64);
pub type Blows = HashMap<Key, f64>;

const COLUMNS: [&str; 6] = ["cell", "coin", "sd", "t_bounce_ms", "gone", "blow_pct"];

#[must_use]
pub fn key(l: &Lot) -> Key {
    (l.stream != Stream::V4, l.grid, l.coin.clone(), l.sd, l.send)
}

/// The stop of a lot of this blow, % of its entry.
#[must_use]
pub fn stop(blow: f64) -> f64 {
    (blow / 4.0).min(5.0)
}

/// The four grids' lists of one directory.
pub fn read(dir: &Path, into: &mut Blows) -> Result<()> {
    for grid in GRIDS {
        let path = dir.join(format!("sn/p{grid}/blow-orders.tsv"));
        let file = File::open(&path).with_context(|| path.display().to_string())?;
        add(BufReader::new(file), grid, into).with_context(|| path.display().to_string())?;
    }
    Ok(())
}

/// One list of one grid: version 4's cells and the sticks', every order sent.
pub fn add(from: impl BufRead, grid: u32, into: &mut Blows) -> Result<()> {
    let mut lines = from.lines();
    let head = lines.next().context("an empty list")??;
    let head: Vec<&str> = head.split('\t').collect();
    let mut at = [0; 6];
    for (place, name) in at.iter_mut().zip(COLUMNS) {
        *place = head
            .iter()
            .position(|h| *h == name)
            .with_context(|| format!("no column {name}"))?;
    }
    for line in lines {
        let line = line?;
        let f: Vec<&str> = line.split('\t').collect();
        let get = |i: usize| {
            at.get(i)
                .and_then(|&k| f.get(k))
                .copied()
                .with_context(|| line.clone())
        };
        let stick = match get(0)? {
            "7103" | "8503" | "8504" | "8506" | "8508" => false,
            "8703" | "8704" | "8706" | "8708" => true,
            _ => continue,
        };
        if get(4)? == "not sent" {
            continue;
        }
        let key = (
            stick,
            grid,
            get(1)?.to_owned(),
            get(2)?.parse()?,
            get(3)?.parse()?,
        );
        let blow: f64 = get(5)?.parse()?;
        if let Some(was) = into.insert(key, blow) {
            ensure!((was - blow).abs() < 1e-9, "one order, two blows: {line}");
        }
    }
    Ok(())
}
