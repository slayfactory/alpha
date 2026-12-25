//! The contracts of the seen days, from `bans.tsv` and `seen-pairs.tsv`.

use super::play::{self, Event};
use super::{need, Args, Stage};
use crate::notices::columns;
use anyhow::{Context, Result};

/// the settlement average since 11.11.2024
const WINDOW: i64 = 30;

fn events(a: &Args) -> Result<Vec<Event>> {
    let bans = columns(
        need(a.bans.as_ref(), "bans")?,
        &["coin", "from_ms", "to_ms"],
    )?;
    let pairs = columns(need(a.pairs.as_ref(), "pairs")?, &["coin", "post_ms"])?;
    let bounds = play::bounds(need(a.bounds.as_ref(), "bounds")?)?;
    let mut out = Vec::new();
    for row in bans {
        let [coin, from, to] = row.as_slice() else {
            continue;
        };
        // the first post that names the coin: a settlement is often told by a spot or a swap post
        let post = pairs
            .iter()
            .filter(|p| p.first() == Some(coin))
            .filter_map(|p| p.get(1)?.parse::<i64>().ok())
            .min()
            .with_context(|| format!("no post of {coin}"))?;
        out.push(Event::new(
            &bounds,
            coin,
            post,
            from.parse()?,
            to.parse()?,
            WINDOW,
        ));
    }
    out.sort_by(|a, b| (a.end, &a.coin).cmp(&(b.end, &b.coin)));
    Ok(out)
}

pub fn run(a: &Args) -> Result<String> {
    let events = events(a)?;
    match a.stage {
        Stage::SeenWant => {
            play::want(&events, &a.out)?;
            Ok(format!("contracts {}", events.len()))
        }
        _ => play::all(&events, need(a.files.as_ref(), "files")?, &a.out),
    }
}
