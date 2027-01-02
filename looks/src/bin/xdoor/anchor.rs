//! TK-1129 `kb/task/TK-1129/money-by-ms.md`: the reader's lots by the engine's exits, the critic's way
//! (`tk1129-critic-2027-01-02-money-by-ms.md`): each lot gets the engine's exit minus the reader's exit of the same send at 4 ms
//! (`ctl-stored` against `ctl-walk`), the stream's mean where the send has no stored lot; where the stop on the exchange did the
//! closing, an engine exit over 1 % worse is not applied (that is the engine's own late stop).
//!
//! `xdoor anchor CTL SRC OUT ARM...`: CTL and SRC = money directories with `p*/`; each ARM (`<scenario>-lim-<set>`, its `-own-`
//! twin beside it) of SRC is written to OUT/p*/ARM.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use alpha_rows::table::{Lot, Stream, Table};
use anyhow::{bail, ensure, Context, Result};

use super::save;

#[cfg(test)]
#[path = "anchor_tests.rs"]
mod tests;

/// An engine's exit this much worse than the reader's is its own late stop.
const LATE_STOP: f64 = -0.01;

/// (stream, grid, coin, side, signal)
type Send = (u8, u32, String, i8, i64);

fn class(stream: Stream) -> u8 {
    match stream {
        Stream::V4 => 0,
        Stream::S => 1,
        Stream::C => 2,
    }
}

fn cap(stream: Stream) -> f64 {
    if stream == Stream::V4 {
        500.0
    } else {
        300.0
    }
}

/// The exact 11 ms pass stamps its send 3 ms after the signal (its table's flight is 8).
fn send(l: &Lot) -> Send {
    let signal = if l.arrive - l.send == 8 {
        l.send - 3
    } else {
        l.send
    };
    (class(l.stream), l.grid, l.coin.clone(), l.sd, signal)
}

/// What the engine's exits add to the reader's: by send, else the stream's mean by the order's $.
struct Anchor {
    by: HashMap<Send, f64>,
    mean: [f64; 3],
}

impl Anchor {
    fn new(stored: &[Lot], walked: &[Lot]) -> Self {
        let walk: HashMap<Send, f64> = walked.iter().map(|l| (send(l), l.limit.net)).collect();
        let stored: HashMap<Send, (f64, f64)> = stored
            .iter()
            .map(|l| (send(l), (l.limit.net, l.size.min(cap(l.stream)))))
            .collect();
        let (mut by, mut sums) = (HashMap::new(), [(0.0, 0.0); 3]);
        let mut keys: Vec<&Send> = stored.keys().collect();
        keys.sort();
        for k in keys {
            let (Some(&(net, size)), Some(&own)) = (stored.get(k), walk.get(k)) else {
                continue;
            };
            let d = net - own;
            if let Some(s) = sums.get_mut(usize::from(k.0)) {
                s.0 += d * size;
                s.1 += size;
            }
            by.insert(k.clone(), d);
        }
        let mean = sums.map(|(a, b)| if b > 0.0 { a / b } else { 0.0 });
        Anchor { by, mean }
    }

    /// The lot by the engine's exit; `own` = what its twin with our own sale as the stop made, where there is one.
    fn apply(&self, l: &mut Lot, own: Option<f64>) {
        let mean = self.mean.get(usize::from(class(l.stream))).copied();
        let d = self
            .by
            .get(&send(l))
            .copied()
            .unwrap_or_else(|| mean.unwrap_or(0.0));
        let stopped = own.is_some_and(|x| (l.limit.net - x).abs() > 1e-9);
        if !(stopped && d < LATE_STOP) {
            l.limit.net += d;
        }
    }
}

/// The tables of `arm` in every piece of `dir`: (piece, table).
fn tables(dir: &Path, arm: &str) -> Result<Vec<(String, Table)>> {
    let mut pieces: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| dir.display().to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join(arm).is_dir())
        .collect();
    pieces.sort();
    let mut out = Vec::new();
    for p in pieces {
        let piece = p
            .file_name()
            .and_then(|n| n.to_str())
            .context("a piece's name")?
            .to_owned();
        for f in std::fs::read_dir(p.join(arm))? {
            out.push((piece.clone(), Table::read(&f?.path())?));
        }
    }
    ensure!(!out.is_empty(), "{}: no piece holds {arm}", dir.display());
    Ok(out)
}

fn lots(dir: &Path, arm: &str) -> Result<Vec<Lot>> {
    Ok(tables(dir, arm)?
        .into_iter()
        .flat_map(|(_, t)| t.lots)
        .collect())
}

/// (stream, grid, coin, side, arrival) of a lot and of its twin.
fn twin(l: &Lot) -> (u8, u32, String, i8, i64) {
    (class(l.stream), l.grid, l.coin.clone(), l.sd, l.arrive)
}

pub fn run(a: &[String]) -> Result<()> {
    let [ctl, src, out, arms @ ..] = a else {
        bail!("usage: xdoor anchor CTL SRC OUT ARM...");
    };
    let (ctl, src) = (Path::new(ctl), Path::new(src));
    let anchor = Anchor::new(&lots(ctl, "ctl-stored-c")?, &lots(ctl, "ctl-walk-c")?);
    println!(
        "sends anchored one by one {}\tstream means, bps: v4 {:.1} s {:.1} c {:.1}",
        anchor.by.len(),
        anchor.mean[0] * 1e4,
        anchor.mean[1] * 1e4,
        anchor.mean[2] * 1e4
    );
    for arm in arms {
        let own: HashMap<_, f64> = lots(src, &arm.replace("-lim-", "-own-"))?
            .iter()
            .map(|l| (twin(l), l.limit.net))
            .collect();
        for (piece, mut table) in tables(src, arm)? {
            for l in &mut table.lots {
                let own = own.get(&twin(l)).copied();
                anchor.apply(l, own);
            }
            save(&table, &Path::new(out).join(piece).join(arm))?;
        }
    }
    Ok(())
}
