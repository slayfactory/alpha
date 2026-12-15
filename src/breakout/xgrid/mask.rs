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
use super::table::Table;
use crate::breakout::params::{parse_variant_on, Params};
use anyhow::{bail, Context, Result};
use std::path::Path;

#[cfg(test)]
mod tests;

/// An entry config of a batch run: the id of the batch config (the first token of its engine line) and its params (the base graph plus the line).
#[derive(Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub p: Params,
}

/// The entries file: one engine variant line per entry config, as given to `breakout tick --variants` when the batch was built (blank lines and `#` comments are skipped).
pub fn parse_entries(text: &str, base: &Params) -> Result<Vec<Entry>> {
    let mut out: Vec<Entry> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (id, p) = parse_variant_on(line, base).with_context(|| line.to_string())?;
        if out.iter().any(|e| e.id == id) {
            bail!("entries: the config id {id} is given twice");
        }
        out.push(Entry { id, p });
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
        let i = b
            .index_of(&e.id)
            .with_context(|| format!("{}: no entry config {} in the batch", dir.display(), e.id))?;
        if b.cfgs[i].params_debug != format!("{:?}", e.p) {
            bail!(
                "{}: the batch config {} was built with other keys than its line in --entries (graph / keys differ); rebuild the batch or pass the line it was built with",
                dir.display(),
                e.id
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
