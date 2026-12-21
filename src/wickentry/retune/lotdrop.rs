//! TK-1125 S-part (PS-1452, PS-1453 N3, PS-1459 § 3): the lot filter of the risk step, `alpha-wickentry retune run --lot-drop-file <drop.tsv>`.
//!
//! The file holds one lot key per line, `coin<TAB>sd<TAB>rung<TAB>t_in_ms` (the columns `coin`, `sd`, `rung`, `t_in_ms` of `fills.tsv`; `sd` = 1 long, -1 short). The list is made after a run from that run's own `fills.tsv`
//! (the entry participation of every lot in the window `fill`, `fill-real`), once per pass: a key is out when it is above the bar in ANY row of the pass where it appears, and it is then out in EVERY row of that pass
//! where it appears (the same file is read by every cell of the pass). A lot that is out is taken out of the walk's fills of its (cell, phase) before the book, the marks, the positions and the dump are made, so the book of that
//! row is the book without that lot: its marks, its P&L and its place in a position are gone, no other lot is walked again and no lot replaces it.
//!
//! The counts of what was taken out per (cell, phase), with the stored net in $, are written to `lotdrop.tsv` (the acceptance check of PS-1453 R3: the count and the net of a one-coin filter equal the coin's lots in `fills.tsv`).
//! An empty file (header only) takes nothing out, and the run is the run without the flag, bit for bit (the first acceptance check of PS-1452).

use crate::wickentry::engine::Fill;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The header of the key file.
pub const HEAD: &str = "coin\tsd\trung\tt_in_ms";
/// The header of `lotdrop.tsv`.
pub const OUT_HEAD: &str = "cell\tphase\tlots_out\tnet_usd_out\n";

/// One lot: the coin id, the side (true = long), the rung and the entry time in ms.
type Key = (u16, bool, usize, i64);

/// The lots that are out.
#[derive(Debug, Default)]
pub struct LotDrop {
    keys: HashSet<Key>,
}

impl LotDrop {
    /// Parses the key file; `ids` maps a coin name to the id of the run. A coin the run does not know, a repeated key or a malformed line is an error: a filter that silently skips a key is not a filter.
    pub fn parse(text: &str, ids: &HashMap<String, u16>) -> Result<LotDrop> {
        let mut lines = text.lines();
        let head = lines
            .next()
            .ok_or_else(|| anyhow!("lot-drop file: empty"))?;
        if head.trim_end() != HEAD {
            bail!("lot-drop file: the header must be `{HEAD}`, found `{head}`");
        }
        let mut keys = HashSet::new();
        for (n, line) in lines.enumerate() {
            let line = line.trim_end();
            if line.is_empty() {
                continue;
            }
            let mut f = line.split('\t');
            let (Some(coin), Some(sd), Some(rung), Some(t_in), None) =
                (f.next(), f.next(), f.next(), f.next(), f.next())
            else {
                bail!(
                    "lot-drop file: line {}: four tab-separated columns expected",
                    n + 2
                );
            };
            let id = *ids
                .get(coin)
                .ok_or_else(|| anyhow!("lot-drop file: line {}: unknown coin {coin}", n + 2))?;
            let long = match sd {
                "1" => true,
                "-1" => false,
                other => bail!(
                    "lot-drop file: line {}: sd must be 1 or -1, found {other}",
                    n + 2
                ),
            };
            let rung: usize = rung
                .parse()
                .with_context(|| format!("lot-drop file: line {}: rung", n + 2))?;
            let t_in: i64 = t_in
                .parse()
                .with_context(|| format!("lot-drop file: line {}: t_in_ms", n + 2))?;
            if !keys.insert((id, long, rung, t_in)) {
                bail!("lot-drop file: line {}: the key is repeated", n + 2);
            }
        }
        Ok(LotDrop { keys })
    }

    pub fn read(path: &Path, ids: &HashMap<String, u16>) -> Result<LotDrop> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("read lot-drop file {}", path.display()))?;
        Self::parse(&text, ids)
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    fn has(&self, coin: u16, f: &Fill) -> bool {
        self.keys.contains(&(coin, f.sd > 0.0, f.rung, f.t_in))
    }

    /// Takes the lots that are out of `fills` (the others keep their order) and returns how many of them entered before `ms1` (the lots the book and `fills.tsv` hold) and their stored net in $ by `usd`.
    pub fn take_out(
        &self,
        coin: u16,
        fills: &mut Vec<Fill>,
        ms1: i64,
        usd: impl Fn(&Fill) -> f64,
    ) -> (u64, f64) {
        if self.keys.is_empty() {
            return (0, 0.0);
        }
        let (mut n, mut net) = (0u64, 0.0f64);
        fills.retain(|f| {
            if !self.has(coin, f) {
                return true;
            }
            if f.t_in < ms1 {
                n += 1;
                net += usd(f);
            }
            false
        });
        (n, net)
    }
}
