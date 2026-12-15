//! TK-1112 part B: the entry configs of a batch as ONE axis of a run (`en`).
//!
//! A batch (`batch.rs`) is the union of the signal streams of N entry configs of a window in one superset table, each config holding two bit masks over it (`in`, `drop`). Until now a run read the
//! masked view of ONE config (`batch::read_table`: a copy of the config's rows, a table of its own) and every further entry config was a further run that paid the table read and the whole exit
//! work again, although the lots are the union's rows. Here the run reads the superset once and a config is a list of its rows in it (`Batch::mask_rows`, `walk::View::masks`); the spec's axis
//! `en` is an exact axis of the portfolio grid (`pgrid.rs`, kept first) and the walk takes the rows of `PortC::mask` only, each in the form that config has it (`walk.rs`). The outcome of a lot under
//! an exit config is computed once for all configs (the rows are the union's, `eval.rs` runs the lots of the table it is given), the walks run per config.
//!
//! Equality with the separate runs is exact by construction and by test (`mask/tests.rs`): the walk skips a row that is not the config's before anything else (the book, the margin recorder), so
//! it sees the same rows in the same order as on the view; level ids are a relabelling; the dropped form is the config's `drop` bit with `F_WOULD` from the row class, as `Batch::view` makes it.

use super::batch::Batch;
use super::plug::ValTab;
use super::table::Table;
use super::walk::{MR_DROP, MR_WOULD};
use crate::breakout::params::{parse_variant_on, FilterCfg, Params};
use anyhow::{bail, Context, Result};
use std::path::Path;

#[cfg(test)]
mod tests;

/// An entry config of a batch run: its id (the first token of its engine line) and its params (the base graph plus the line). `from`: a config of the batch that has no filter, with this line's
/// filter (`fa fo fv`, with `fu`) put on its rows at load — a value column of the tables, known at the signal (TK-1112 F3); `None`: the line is the batch config `id` itself.
#[derive(Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub p: Params,
    pub from: Option<String>,
}

/// `from=<batch config id>` out of an entry line: (the line without it, the id).
fn take_from(line: &str) -> (String, Option<String>) {
    let mut from = None;
    let kept: Vec<&str> = line
        .split_whitespace()
        .filter(|t| match t.strip_prefix("from=") {
            Some(v) => {
                from = Some(v.to_string());
                false
            }
            None => true,
        })
        .collect();
    (kept.join(" "), from)
}

/// The entries file: one engine variant line per entry config, as given to `breakout tick --variants` when the batch was built (blank lines and `#` comments are skipped). A line with
/// `from=<id>` is not a batch config of its own: the batch config `<id>` (no filter) with the filter of the line on a value column of the tables — `<new id> from=<id> <the keys of <id>> fa=<column>
/// fo=<hi|lo> fv=<threshold> [fu=0|1]`.
pub fn parse_entries(text: &str, base: &Params) -> Result<Vec<Entry>> {
    let mut out: Vec<Entry> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (text, from) = take_from(line);
        let (id, p) = parse_variant_on(&text, base).with_context(|| line.to_string())?;
        if out.iter().any(|e| e.id == id) {
            bail!("entries: the config id {id} is given twice");
        }
        if from.is_some() && !(p.filt.on() && p.filt.hi.is_some() && p.filt.v.is_some()) {
            bail!("entries: {id}: `from=` puts a filter on a batch config, the line needs `fa=<column> fo=<hi|lo> fv=<threshold>`");
        }
        out.push(Entry { id, p, from });
    }
    if out.is_empty() {
        bail!("entries: no entry config lines");
    }
    if out.len() > usize::from(u16::MAX) {
        bail!("entries: at most {} entry configs", u16::MAX);
    }
    Ok(out)
}

/// The superset table of the batch in `dir` (with the derived lot index) and, per entry config of the run, its rows in it (`Batch::mask_rows`) — the input of a mask-axis run (TK-1112). Every
/// config is found by its id and must be the one the entry line describes (`params_debug`); the table carries the params of the first entry, as a single table does.
pub fn read_masked(dir: &Path, entries: &[Entry]) -> Result<(Table, Vec<Vec<u32>>)> {
    if !dir.join("xbatch.json").exists() {
        bail!(
            "{}: not a batch directory (a mask-axis run, `--entries`, reads batches written with `P42_XBATCH`)",
            dir.display()
        );
    }
    let b = Batch::read(dir)?;
    let mut masks = Vec::with_capacity(entries.len());
    for e in entries {
        let bid = e.from.as_deref().unwrap_or(&e.id);
        let i = b
            .index_of(bid)
            .with_context(|| format!("{}: no entry config {bid} in the batch", dir.display()))?;
        // a `from=` line is the batch config plus a filter: the config the batch holds is the line without its filter
        let want = if e.from.is_some() {
            let mut q = e.p.clone();
            q.filt = FilterCfg::default();
            format!("{q:?}")
        } else {
            format!("{:?}", e.p)
        };
        if b.cfgs[i].params_debug != want {
            bail!(
                "{}: the batch config {bid} was built with other keys than its line in --entries{} (graph / keys differ); rebuild the batch or pass the line it was built with",
                dir.display(),
                if e.from.is_some() {
                    ", without the filter (`from=` adds a filter to a config that has none)"
                } else {
                    ""
                }
            );
        }
        masks.push(b.mask_rows(i)?);
    }
    let mut t = b.sup;
    t.meta.params_debug = entries
        .first()
        .map(|e| format!("{:?}", e.p))
        .unwrap_or_default();
    t.derive();
    Ok((t, masks))
}

/// The value columns the filters of the entry lines read (`from=` lines), sorted, once each: what the ledger counts as the columns the run used.
pub fn used_columns(entries: &[Entry]) -> Vec<String> {
    let mut u: Vec<String> = entries
        .iter()
        .filter(|e| e.from.is_some())
        .map(|e| e.p.filt.name.clone())
        .collect();
    u.sort();
    u.dedup();
    u
}

/// The rows of the `from=` entries: the rows of the batch config they filter, with the rows the filter drops in their dropped form (`MR_DROP`, and `MR_WOULD` because every listed row of a config
/// without a filter is a row the walk would take) — what `batch.rs` makes of the same candidates when the engine's `fa fo fv` was on at the build (`F_DROPPED | F_WOULD`). The decision is the
/// engine's own, `ftab::passes` over the column (`ValTab::drop_mask`), which refuses a column that is not known at the signal (a mask on it would be look-ahead) and an unknown name. The walk
/// then reads `fu` as it reads it on the table of the engine's filter: with `fu = 0` a dropped row is not there, with `fu = 1` it uses its level up. Returns, per entry, the rows the filter dropped
/// (a bit per row of the table; empty for an entry without a filter): `View::filt`.
pub fn derive_lists(
    masks: &mut [Vec<u32>],
    entries: &[Entry],
    vt: Option<&ValTab>,
    dir: &Path,
) -> Result<Vec<Vec<u64>>> {
    let mut dropped: Vec<Vec<u64>> = vec![Vec::new(); entries.len()];
    for ((e, list), seen) in entries.iter().zip(masks.iter_mut()).zip(dropped.iter_mut()) {
        if e.from.is_none() {
            continue;
        }
        let Some(vt) = vt else {
            bail!(
                "{}: the entry {} filters on the column {} but the tables have no value columns (run `breakout xcols` on the batch's `super` directory)",
                dir.display(),
                e.id,
                e.p.filt.name
            );
        };
        let f = &e.p.filt;
        let drop = vt
            .drop_mask(&f.name, f.hi == Some(true), f.v.unwrap_or(0.0))
            .with_context(|| format!("{}: entry {}", dir.display(), e.id))?;
        // the rows the filter itself dropped (`View::filt`): the same-count null of the critic draws as many rows from the rows the filter could have dropped (`signull.rs`)
        let rows = list
            .iter()
            .map(|x| (*x >> 2) as usize)
            .max()
            .map_or(0, |m| m + 1);
        *seen = vec![0u64; rows.div_ceil(64)];
        for x in list.iter_mut() {
            let r = (*x >> 2) as usize;
            if *x & (MR_DROP | MR_WOULD) == 0
                && drop.get(r / 64).is_some_and(|w| w >> (r % 64) & 1 != 0)
            {
                *x |= MR_DROP | MR_WOULD;
                seen[r / 64] |= 1 << (r % 64);
            }
        }
    }
    Ok(dropped)
}
