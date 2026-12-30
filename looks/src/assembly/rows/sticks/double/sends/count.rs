//! Sent orders of one cell in the engine's list = the orders in the table + those left out, each under its named reason, by
//! stream and list / still coins. A remainder is an order the reader lost without saying why.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use alpha_rows::table::Stream;
use anyhow::{ensure, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Coins {
    List,
    Still,
    Neither,
}

/// One stream on one kind of coins.
#[derive(Default)]
struct Kind {
    sent: usize,
    left: BTreeMap<&'static str, usize>,
}

#[derive(Default)]
pub(super) struct Count {
    /// every sent line of the engine's list
    pub(super) sent: usize,
    /// the lines left out before a rule could be asked
    early: BTreeMap<&'static str, usize>,
    kinds: BTreeMap<(Option<Stream>, Coins), Kind>,
}

impl Count {
    pub(super) fn before(&mut self, why: &'static str) {
        *self.early.entry(why).or_default() += 1;
    }

    pub(super) fn order(
        &mut self,
        stream: Option<Stream>,
        coins: Coins,
        why: Option<&'static str>,
    ) {
        let kind = self.kinds.entry((stream, coins)).or_default();
        kind.sent += 1;
        if let Some(why) = why {
            *kind.left.entry(why).or_default() += 1;
        }
    }

    /// The count's lines, or the first kind whose orders do not add up. `table` = (stream, a still coin) of the cell's orders
    /// in the written table.
    pub(super) fn check(
        &self,
        range: &str,
        cell: u32,
        table: impl Iterator<Item = (Stream, bool)>,
    ) -> Result<String> {
        let mut taken: BTreeMap<(Option<Stream>, Coins), usize> = BTreeMap::new();
        for (stream, still) in table {
            let coins = if still { Coins::Still } else { Coins::List };
            *taken.entry((Some(stream), coins)).or_default() += 1;
        }
        let mut out = String::new();
        let mut line =
            |stream: Option<Stream>, coins: &str, sent: usize, held: usize, why: &str| {
                let stream = stream.map_or_else(|| "-".to_owned(), |s| format!("{s:?}"));
                let _ = writeln!(
                    out,
                    "count\t{range}\t{cell}\t{stream}\t{coins}\t{sent}\t{held}\t{}\t{why}",
                    sent - held
                );
            };
        let mut all = 0;
        for (why, &n) in &self.early {
            line(None, "-", n, 0, why);
            all += n;
        }
        for (&(stream, coins), kind) in &self.kinds {
            let held = taken.remove(&(stream, coins)).unwrap_or(0);
            let left: usize = kind.left.values().sum();
            ensure!(
                kind.sent == held + left,
                "{range} cell {cell}: {stream:?} {coins:?}: {} sent, {held} in the table, {left} left out by name",
                kind.sent
            );
            let why: Vec<String> = kind.left.iter().map(|(w, n)| format!("{w}: {n}")).collect();
            let name = format!("{coins:?}").to_lowercase();
            line(stream, &name, kind.sent, held, &why.join("; "));
            all += kind.sent;
        }
        ensure!(
            taken.is_empty(),
            "{range} cell {cell}: orders in the table that the list does not count: {taken:?}"
        );
        ensure!(
            all == self.sent,
            "{range} cell {cell}: {} sent lines, {all} counted",
            self.sent
        );
        Ok(out)
    }
}
