//! TK-1108: the variant source of the evaluator — a cartesian spec (`key = v1 v2 …` / `key = lo:hi:step`, one line per axis) or an explicit list of engine cell lines —
//! and the check that every variant stays inside the supported key set of the table (otherwise the field is named and the variant refused).

use super::kernel::ExitC;
use super::mask::Entry;
use super::pgrid::PGrid;
use super::walk::PortC;
use crate::breakout::params::{parse_variant_on, Params};
use anyhow::{bail, Context, Result};

/// Keys of the portfolio part of a variant (they never change a trade, only which signals trade). `en` (TK-1112) picks the entry config of a batch: it changes which signals exist, but only by
/// masks over the one superset table, so it is walked like a portfolio key.
pub const PORT_KEYS: [&str; 14] = [
    "c", "m", "mm", "s_glob", "w", "ww", "p", "busy", "reentry", "fu", "en", "wt", "ln", "cd",
];

/// The keys of the rules on past trades (TK-1114 part P). Not engine keys: they act in the first-come pass over the book's trade list and change no decision of the book, so they are exact axes
/// of the grid (like `wt`) and tokens of a cell line (`ln=2 cd=60`). `ln = N`: skip the next entry after N losses in a row (0 — off); `cd = T`: no entry for T minutes after the close of a stop
/// (0 — off). Both read the counted trades that closed at or before the signal (`walk::fold_path`); the registry entry of each, its look-ahead class and its family, is `plug::PATH_RULES`.
pub const PATH_LN: &str = "ln";
pub const PATH_CD: &str = "cd";

/// The value of a rule key as the field of `PortC`: `ln` the count, `cd` milliseconds from whole minutes. A value is a whole number not below 0; 0 is the rule off.
pub fn path_value(key: &str, text: &str) -> Result<i64> {
    let v: u32 = text
        .trim()
        .parse()
        .with_context(|| format!("{key}={text}: a whole number not below 0 (0 = off)"))?;
    Ok(match key {
        PATH_LN => i64::from(v),
        PATH_CD => i64::from(v) * 60_000,
        _ => bail!("`{key}` is not a rule on past trades"),
    })
}

/// The key of the stake weight axis (TK-1114 part S): a value is the name of a weight column of the tables (a value column known at the signal, value = the weight, in [0, 1]) or `one` (every
/// trade at the engine's stake). It changes no decision of the book, only the money of each accepted trade, so it is an exact axis walked after the numeric ones (`pgrid.rs`).
pub const WEIGHT_KEY: &str = "wt";
/// The weight of the engine's own stake: no column.
pub const WEIGHT_ONE: &str = "one";
/// The parity control: every weight 2 (above the cap of 1, leverage — it proves that the money of a cell is the engine's times the weight, never a result).
pub const WEIGHT_TWO: &str = "two";

/// The weight columns a run needs, in order of first appearance, `one` left out (index `k` of the list is `PortC::wt = k + 1`).
pub fn weight_names<'a>(vals: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in vals {
        if v != WEIGHT_ONE && !out.iter().any(|x| x == v) {
            out.push(v.to_string());
        }
    }
    out
}

/// `PortC::wt` of a weight name: 0 for `one`, else 1 + its place in `names`.
pub fn weight_index(name: &str, names: &[String]) -> Option<u16> {
    if name == WEIGHT_ONE {
        return Some(0);
    }
    names
        .iter()
        .position(|x| x == name)
        .and_then(|i| u16::try_from(i + 1).ok())
}

/// The weight columns a spec file or a cell file asks for (before the tables are read: the loader needs the names): the values of the `wt` axis, or the `wt=<name>` tokens of the cell lines.
pub fn weight_names_in(text: &str, is_spec: bool) -> Result<Vec<String>> {
    if is_spec {
        let axes = parse_spec(text)?;
        Ok(weight_names(
            axes.iter()
                .filter(|a| a.key == WEIGHT_KEY)
                .flat_map(|a| a.vals.iter().map(String::as_str)),
        ))
    } else {
        let vals: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter_map(|l| take_key(l, "wt=").1)
            .collect();
        Ok(weight_names(vals.iter().map(String::as_str)))
    }
}

/// The key of the entry-config axis and the value that stands for every config of the entries file.
pub const ENTRY_KEY: &str = "en";
pub const ENTRY_ALL: &str = "all";

#[derive(Clone, Debug)]
pub struct Axis {
    pub key: String,
    pub vals: Vec<String>,
}

/// Values of an axis: a list (`1 2 3`, commas allowed) or a range `lo:hi:step` (inclusive, decimal arithmetic on the digits of the step and the ends).
pub fn parse_values(v: &str) -> Result<Vec<String>> {
    let v = v.trim();
    if v.contains(':') && !v.contains(' ') && !v.contains(',') {
        let parts: Vec<&str> = v.split(':').collect();
        if parts.len() != 3 {
            bail!("range must be lo:hi:step, got `{v}`");
        }
        let dec = |s: &str| s.split_once('.').map_or(0, |(_, f)| f.len());
        let d = dec(parts[0]).max(dec(parts[1])).max(dec(parts[2]));
        let scale = 10i64.pow(d as u32);
        let to = |s: &str| -> Result<i64> {
            let f: f64 = s.parse().with_context(|| format!("number `{s}`"))?;
            Ok((f * scale as f64).round() as i64)
        };
        let (lo, hi, st) = (to(parts[0])?, to(parts[1])?, to(parts[2])?);
        if st <= 0 || hi < lo {
            bail!("range `{v}`: step must be > 0 and hi ≥ lo");
        }
        let mut out = Vec::new();
        let mut x = lo;
        while x <= hi {
            out.push(if d == 0 {
                format!("{x}")
            } else {
                // fixed digits, then trim the trailing zeros so the text equals what a person writes
                let s = format!("{:.*}", d, x as f64 / scale as f64);
                let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
                if s.is_empty() {
                    "0".to_string()
                } else {
                    s
                }
            });
            x += st;
        }
        return Ok(out);
    }
    let vals: Vec<String> = v
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    if vals.is_empty() {
        bail!("empty axis");
    }
    Ok(vals)
}

pub fn parse_spec(text: &str) -> Result<Vec<Axis>> {
    let mut axes = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            bail!("spec line {}: expected `key = values`", n + 1);
        };
        axes.push(Axis {
            key: k.trim().to_string(),
            vals: parse_values(v).with_context(|| format!("spec line {}", n + 1))?,
        });
    }
    Ok(axes)
}

/// The engine's reference cells may carry the external exit `xx` (TK-951), which the grid reads as the rule column `xr` (the reference of the rule-exit parity): everything else as `check_supported`.
pub fn check_supported_xref(p: &Params, base: &Params) -> Result<()> {
    let mut q = p.clone();
    q.exit.xx = base.exit.xx;
    check_supported(&q, base)
}

/// Names the first differing field when `p` leaves the supported set around the table's base config.
pub fn check_supported(p: &Params, base: &Params) -> Result<()> {
    let mut q = p.clone();
    let (e, b) = (&mut q.exit, &base.exit);
    e.s_pm = b.s_pm;
    e.n_tp = b.n_tp;
    e.t_low_m = b.t_low_m;
    e.t_high_m = b.t_high_m;
    e.q_pct = b.q_pct;
    e.tp_gamma_m = b.tp_gamma_m;
    e.tp_kappa_m = b.tp_kappa_m;
    e.be = b.be;
    e.be_mode = b.be_mode;
    e.tr = b.tr;
    e.a_m = b.a_m;
    e.r_m = b.r_m;
    e.rt_f_pm = b.rt_f_pm;
    e.rt_k = b.rt_k;
    e.w2_pct = b.w2_pct;
    let (pq, pb) = (&mut q.port, &base.port);
    pq.cool_min = pb.cool_min;
    pq.m_stops = pb.m_stops;
    pq.mm_min = pb.mm_min;
    pq.s_glob = pb.s_glob;
    pq.w_min = pb.w_min;
    pq.ww_min = pb.ww_min;
    pq.p = pb.p;
    pq.reentry = pb.reentry;
    pq.busy = pb.busy;
    q.filt.fu = base.filt.fu;
    if q == *base {
        return Ok(());
    }
    let (a, b) = (format!("{q:#?}"), format!("{base:#?}"));
    let diff: Vec<String> = a
        .lines()
        .zip(b.lines())
        .filter(|(x, y)| x != y)
        .map(|(x, y)| format!("{} (table: {})", x.trim(), y.trim()))
        .take(6)
        .collect();
    bail!(
        "variant leaves the table's entry config / the supported keys — differing fields: {}",
        diff.join("; ")
    )
}

/// The variants of a run.
#[allow(clippy::large_enum_variant)]
pub enum Source {
    /// Cartesian product: exit axes (E index, last axis fastest) × the portfolio grid (`PGrid`, decomposed into margin boxes by the evaluator).
    Grid {
        base: Params,
        exit_axes: Vec<Axis>,
        pgrid: PGrid,
        /// The fire columns of the tables (`xcols`): the values of the exit key `xr` (`none` = no rule).
        fire_names: Vec<String>,
    },
    /// Explicit engine lines: variant `i` = E `i` with its own single portfolio config.
    List {
        names: Vec<String>,
        exits: Vec<ExitC>,
        ports: Vec<PortC>,
    },
}

/// The exit key of the rule exit: the name of a fire column of `xcols` (the earlier of the position's own exit and the rule's fire exits), `none` = no rule.
pub const RULE_KEY: &str = "xr";

/// Index of a rule name in the fire columns; `none` → no rule; an unknown name is an error naming the first columns.
fn rule_index(name: &str, fire_names: &[String]) -> Result<Option<usize>> {
    if name == "none" {
        return Ok(None);
    }
    match fire_names.iter().position(|n| n == name) {
        Some(i) => Ok(Some(i)),
        None if fire_names.is_empty() => {
            bail!("xr={name}: the tables have no rule columns (run `alpha breakout xcols` on them)")
        }
        None => bail!(
            "xr={name}: not a fire column of the tables (first of {}: {})",
            fire_names.len(),
            fire_names
                .iter()
                .take(6)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// `<prefix>VALUE` (`xr=`, `en=`) out of a cell line: (the line without it, the value).
fn take_key(line: &str, prefix: &str) -> (String, Option<String>) {
    let mut val = None;
    let kept: Vec<&str> = line
        .split_whitespace()
        .filter(|t| match t.strip_prefix(prefix) {
            Some(v) => {
                val = Some(v.to_string());
                false
            }
            None => true,
        })
        .collect();
    (kept.join(" "), val)
}

fn radix(mut i: u64, axes: &[Axis]) -> Vec<usize> {
    let mut r = vec![0usize; axes.len()];
    for (k, a) in axes.iter().enumerate().rev() {
        let n = a.vals.len() as u64;
        r[k] = (i % n) as usize;
        i /= n;
    }
    r
}

fn count(axes: &[Axis]) -> u64 {
    axes.iter().map(|a| a.vals.len() as u64).product()
}

impl Source {
    pub fn from_spec(
        base: &Params,
        axes: Vec<Axis>,
        side: i64,
        lat_ms: i64,
        fire_names: &[String],
        entries: &[Entry],
    ) -> Result<Source> {
        let (mut ex_ax, mut po_ax) = (Vec::new(), Vec::new());
        for mut a in axes {
            if a.key == ENTRY_KEY && a.vals.len() == 1 && a.vals[0] == ENTRY_ALL {
                a.vals = entries.iter().map(|e| e.id.clone()).collect();
            }
            if PORT_KEYS.contains(&a.key.as_str()) {
                po_ax.push(a);
            } else {
                ex_ax.push(a);
            }
        }
        if entries.len() > 1 && !po_ax.iter().any(|a| a.key == ENTRY_KEY) {
            bail!(
                "the entries file has {} configs: pick them with an `en = <id> …` axis (or `en = all`)",
                entries.len()
            );
        }
        // every value of a portfolio axis must parse, validate and stay inside the supported set (checked inside `PGrid::new`); an exit value is checked when its config is compiled
        let pgrid = PGrid::new(base, &po_ax, entries)?;
        let src = Source::Grid {
            base: base.clone(),
            exit_axes: ex_ax,
            pgrid,
            fire_names: fire_names.to_vec(),
        };
        // every rule name must be a fire column of the tables (a typo is not a silent `none`)
        if let Source::Grid { exit_axes, .. } = &src {
            for a in exit_axes.iter().filter(|a| a.key == RULE_KEY) {
                for v in &a.vals {
                    rule_index(v, fire_names)?;
                }
            }
        }
        // compile the first and the last exit config now: an unsupported key or a bad value stops the run before the work starts
        for e in [0, src.e_count().saturating_sub(1)] {
            src.exit_at(e, side, lat_ms)?;
        }
        Ok(src)
    }

    pub fn from_lines(
        base: &Params,
        text: &str,
        side: i64,
        lat_ms: i64,
        fire_names: &[String],
        entries: &[Entry],
    ) -> Result<Source> {
        let (mut names, mut exits, mut ports) = (Vec::new(), Vec::new(), Vec::new());
        let wts = weight_names_in(text, false)?;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            // `xr=<fire column>` and `en=<entry id>` are not engine keys: taken out of the line before the engine parses it
            let (line, rule) = take_key(line, "xr=");
            let (line, en) = take_key(&line, "en=");
            let (line, wt) = take_key(&line, "wt=");
            let (line, ln) = take_key(&line, "ln=");
            let (line, cd) = take_key(&line, "cd=");
            // the line is a variant of its entry config (`fu` needs that config's filter): parsed and checked on it
            let ek = match (&en, entries.len()) {
                (Some(id), _) => {
                    Some(entries.iter().position(|e| e.id == *id).with_context(|| {
                        format!("{line}: en={id} is not an entry config of --entries")
                    })?)
                }
                (None, n) if n > 1 => {
                    bail!("{line}: the entries file has {n} configs: name one with `en=<id>`")
                }
                (None, _) => None,
            };
            let base = ek.map_or(base, |k| &entries[k].p);
            let (id, p) = parse_variant_on(&line, base).with_context(|| line.to_string())?;
            check_supported(&p, base).with_context(|| id.clone())?;
            names.push(id);
            let mut ec = ExitC::new(&p.exit, side, lat_ms)?;
            if let Some(r) = rule {
                ec.rule = rule_index(&r, fire_names)?;
            }
            exits.push(ec);
            let mut pc = PortC::new(&p)?;
            if let Some(k) = ek {
                pc.mask = k as u16;
            }
            if let Some(w) = wt {
                pc.wt = weight_index(&w, &wts).with_context(|| format!("{line}: wt={w}"))?;
            }
            if let Some(x) = ln {
                pc.ln = path_value(PATH_LN, &x).with_context(|| line.to_string())? as u32;
            }
            if let Some(x) = cd {
                pc.cd_ms = path_value(PATH_CD, &x).with_context(|| line.to_string())?;
            }
            ports.push(pc);
        }
        Ok(Source::List {
            names,
            exits,
            ports,
        })
    }

    /// The rules on past trades the run uses, by key (`ln`, `cd`): those with a value above 0 on an axis of the grid or in a cell line.
    pub fn path_rules_used(&self) -> Vec<&'static str> {
        let (mut ln, mut cd) = (false, false);
        match self {
            Source::Grid { pgrid, .. } => {
                for a in &pgrid.axes {
                    let on = a.vals.iter().any(|&v| v != 0);
                    match a.key {
                        super::pgrid::PKey::Ln => ln |= on,
                        super::pgrid::PKey::Cd => cd |= on,
                        _ => {}
                    }
                }
            }
            Source::List { ports, .. } => {
                ln = ports.iter().any(|p| p.ln != 0);
                cd = ports.iter().any(|p| p.cd_ms != 0);
            }
        }
        let mut out = Vec::new();
        if ln {
            out.push(PATH_LN);
        }
        if cd {
            out.push(PATH_CD);
        }
        out
    }

    pub fn e_count(&self) -> u64 {
        match self {
            Source::Grid { exit_axes, .. } => count(exit_axes),
            Source::List { exits, .. } => exits.len() as u64,
        }
    }

    /// Variants of the run as written (every combination of every axis).
    pub fn total(&self) -> u64 {
        match self {
            Source::Grid { pgrid, .. } => self.e_count() * pgrid.np_all,
            Source::List { exits, .. } => exits.len() as u64,
        }
    }

    pub fn exit_at(&self, e: u64, side: i64, lat_ms: i64) -> Result<ExitC> {
        match self {
            Source::Grid {
                base,
                exit_axes,
                fire_names,
                ..
            } => {
                let mut p = base.clone();
                let mut rule = None;
                for (a, &k) in exit_axes.iter().zip(&radix(e, exit_axes)) {
                    if a.key == RULE_KEY {
                        rule = rule_index(&a.vals[k], fire_names)?;
                    } else {
                        p.set(&a.key, &a.vals[k])?;
                    }
                }
                p.validate()?;
                check_supported(&p, base)?;
                let mut c = ExitC::new(&p.exit, side, lat_ms)?;
                c.rule = rule;
                Ok(c)
            }
            Source::List { exits, .. } => Ok(exits[e as usize].clone()),
        }
    }

    /// The exit config and the portfolio config of variant `id` of the run (TK-1112 part D: the cell of a row of the top list).
    pub fn cell_of(&self, id: u64, side: i64, lat_ms: i64) -> Result<(ExitC, PortC)> {
        match self {
            Source::Grid { pgrid, .. } => {
                let pc = pgrid
                    .portc_of_id(id)
                    .with_context(|| format!("variant {id} stands on a value the grid left out"))?;
                Ok((self.exit_at(id / pgrid.np_all, side, lat_ms)?, pc))
            }
            Source::List { exits, ports, .. } => {
                let i = id as usize;
                match (exits.get(i), ports.get(i)) {
                    (Some(e), Some(p)) => Ok((e.clone(), *p)),
                    _ => bail!("variant {id} is not in the list"),
                }
            }
        }
    }

    /// Text of a variant id (`exit keys · portfolio keys` for a grid, the line name for a list).
    pub fn describe(&self, id: u64) -> String {
        match self {
            Source::Grid {
                exit_axes, pgrid, ..
            } => {
                let e = id / pgrid.np_all;
                let mut s = String::new();
                for (a, k) in exit_axes.iter().zip(radix(e, exit_axes)) {
                    s.push_str(&format!("{}={} ", a.key, a.vals[k]));
                }
                s.push_str(&pgrid.describe(id));
                s.trim_end().to_string()
            }
            Source::List { names, .. } => names[id as usize].clone(),
        }
    }
}
