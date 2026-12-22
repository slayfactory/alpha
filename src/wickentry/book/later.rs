//! `book elsewhere`, § 4b: the stop sold later. Reads the columns of `book walk --stop-at` and prices every stopped lot of the taken trades at
//! each moment; the difference is against the run's own delay (`BASE_MS`). A lot with both books known has the real difference; one without
//! has the model's (the gap of its volume band is the same at both moments and cancels) and counts as unknown. A lot whose signal would have
//! filled inside the wait keeps the stop and is counted.

use super::*;

/// the engine's own delay of the stop's order, ms
const BASE_MS: i64 = 100;
/// a touch this soon after the fill stands apart, ms
const SOON_MS: i64 = 30;
/// the cells of the table
const CELLS: [&str; 2] = [MAIN_CELL, "a-be4-w1000"];
const BEST: usize = 10;

/// What the walk says of a later sale.
#[derive(Clone, Copy, Default)]
pub(super) struct Sale {
    /// net, fractions: the model's and, where the book is known, the real one
    model: f64,
    real: Option<f64>,
    signal_first: bool,
}

#[derive(Clone, Default)]
pub(super) struct Stopped {
    touch_ms: i64,
    /// (ms from the trigger, the sale)
    at: Vec<(i64, Sale)>,
}

impl Stopped {
    fn sale(&self, ms: i64) -> Option<Sale> {
        self.at.iter().find(|a| a.0 == ms).map(|a| a.1)
    }
}

/// The moments a walk file holds, from its column names `s<N>_real_bps`.
fn moments(head: &[String]) -> Vec<i64> {
    head.iter()
        .filter_map(|h| h.strip_prefix('s')?.strip_suffix("_real_bps")?.parse().ok())
        .collect()
}

/// The stopped lots of the walk files; empty when no file was walked with `--stop-at`.
pub(super) fn read(paths: &[PathBuf]) -> Result<HashMap<LotId, Stopped>> {
    let mut out = HashMap::new();
    for path in paths {
        let (head, lines) = tsv::open(path)?;
        let asked = moments(&head);
        if asked.is_empty() {
            continue;
        }
        ensure!(
            asked.contains(&BASE_MS),
            "{}: --stop-at without {BASE_MS}",
            path.display()
        );
        let key = tsv::places(&head, ["cell", "phase", "job", "coin", "pos", "lot"])?;
        let place = |name: String| {
            head.iter()
                .position(|h| *h == name)
                .with_context(|| format!("{}: no column {name}", path.display()))
        };
        let touch = place("touch_ms".into())?;
        let columns: Vec<(i64, [usize; 3])> = asked
            .iter()
            .map(|n| {
                Ok((
                    *n,
                    [
                        place(format!("s{n}_model_bps"))?,
                        place(format!("s{n}_real_bps"))?,
                        place(format!("s{n}_signal"))?,
                    ],
                ))
            })
            .collect::<Result<_>>()?;
        for line in lines {
            let line = line?;
            let all: Vec<&str> = line.split('\t').collect();
            let get = |i: usize| all.get(i).copied().unwrap_or("");
            if get(touch).is_empty() {
                continue;
            }
            let [cell, phase, job, coin, pos, lot] = tsv::fields(&line, &key)?;
            let at = columns
                .iter()
                .map(|&(n, [model, real, signal])| {
                    Ok((
                        n,
                        Sale {
                            model: tsv::parse::<f64>(get(model))? * 1e-4,
                            real: get(real).parse::<f64>().ok().map(|v| v * 1e-4),
                            signal_first: get(signal) == "1",
                        },
                    ))
                })
                .collect::<Result<_>>()?;
            out.insert(
                (
                    tsv::parse(cell)?,
                    phase.into(),
                    job.into(),
                    coin.into(),
                    pos.into(),
                    lot.into(),
                ),
                Stopped {
                    touch_ms: tsv::parse(get(touch))?,
                    at,
                },
            );
        }
    }
    Ok(out)
}

/// One taken stopped lot at one moment, $.
#[derive(Clone, Copy)]
struct Row<'a> {
    phase: &'a str,
    sd: i8,
    t_in: i64,
    month: u32,
    soon: bool,
    /// the result at the moment
    usd: f64,
    /// the moment less the run's own delay
    diff: f64,
    known: bool,
    signal_first: bool,
}

/// The rows of the taken stopped lots at `ms`.
fn rows<'a>(
    held: &'a [Held<'_, '_>],
    cell: u32,
    stopped: &HashMap<LotId, Stopped>,
    ms: i64,
) -> Result<Vec<Row<'a>>> {
    let mut out = Vec::new();
    for h in held {
        let t = &h.fill.trade;
        if t.how != HOW_STOP || !t.taken || !t.closed() {
            continue;
        }
        let id = (
            cell,
            t.phase.clone(),
            t.job.clone(),
            t.coin.clone(),
            t.pos.clone(),
            t.lot.clone(),
        );
        let s = stopped.get(&id).with_context(|| {
            format!(
                "{} at {}: a stopped lot with no --stop-at row",
                t.coin, t.t_in
            )
        })?;
        let (base, late) = (
            s.sale(BASE_MS).context("no base moment")?,
            s.sale(ms).context("no moment")?,
        );
        let (diff, known) = match (base.real, late.real) {
            (Some(a), Some(b)) => (b - a, true),
            _ => (late.model - base.model, false),
        };
        // an unknown book: the model less the gap the lot's reading carries (`Item::real` against the model)
        let gap = if h.item.known {
            0.0
        } else {
            h.item.real - h.item.fill.trade.net
        };
        out.push(Row {
            phase: &t.phase,
            sd: t.sd,
            t_in: t.t_in,
            month: month_of(t.t_out),
            soon: s.touch_ms <= SOON_MS,
            usd: t.size * late.real.unwrap_or(late.model + gap),
            diff: t.size * diff,
            known,
            signal_first: late.signal_first,
        });
    }
    Ok(out)
}

/// The rows without the ten best differences of every grid.
fn without_best<'a>(rows: &[Row<'a>]) -> Vec<Row<'a>> {
    let mut by: BTreeMap<&str, Vec<Row<'a>>> = BTreeMap::new();
    for r in rows {
        by.entry(r.phase).or_default().push(*r);
    }
    by.into_values()
        .flat_map(|mut v| {
            v.sort_by(|a, b| b.diff.total_cmp(&a.diff));
            v.into_iter().skip(BEST)
        })
        .collect()
}

/// The columns of one set of rows: the stopped lots' own first, then the difference.
fn columns(ctx: &Ctx, rows: &[Row<'_>]) -> Line {
    let mut l = Line::new();
    let n = float(rows.len());
    num(&mut l, "lots", ctx.per_grid(rows.len()));
    let mut usd: Vec<f64> = rows.iter().map(|r| r.usd).collect();
    usd.sort_by(f64::total_cmp);
    num(&mut l, "mean_usd", mean(&usd));
    // one lot in twenty is worse than this
    let p95 = usd.get(rows.len() / 20).copied().unwrap_or(f64::NAN);
    num(&mut l, "p95_loss_usd", p95);
    num(
        &mut l,
        "worst_usd",
        usd.first().copied().unwrap_or(f64::NAN),
    );
    let diff: f64 = rows.iter().map(|r| r.diff).sum();
    num(&mut l, "diff_usd", diff / ctx.grids);
    let blocks = ctx.by_block(rows.iter().map(|r| (r.t_in, r.diff)));
    let (lo, hi, _) = ctx.band(&blocks);
    num(&mut l, "lo", lo);
    num(&mut l, "hi", hi);
    let fell: Vec<f64> = rows.iter().map(|r| r.diff).filter(|&d| d < 0.0).collect();
    num(&mut l, "fell_on_pct", 100.0 * float(fell.len()) / n);
    num(&mut l, "fell_mean_usd", mean(&fell));
    num(
        &mut l,
        "fell_worst_usd",
        fell.iter().copied().fold(f64::NAN, f64::min),
    );
    num(
        &mut l,
        "signal_first",
        ctx.per_grid(rows.iter().filter(|r| r.signal_first).count()),
    );
    let known = float(rows.iter().filter(|r| r.known).count()) / n;
    num(&mut l, "known_pct", 100.0 * known);
    put(
        &mut l,
        "counted",
        if 1.0 - known <= UNKNOWN_MAX {
            "yes"
        } else {
            "not counted"
        },
    );
    l
}

/// The table: cell, group, moment, side, part. `items` are all the lots of the run.
pub(super) fn table<'a>(
    ctx: &Ctx,
    spots: &[Spot],
    items: &[Item<'_>],
    stopped: &HashMap<LotId, Stopped>,
    taken_of: &dyn Fn(u32, &str, &str) -> &'a outside::Taken,
) -> Result<Vec<Line>> {
    let mut asked: Vec<i64> = stopped
        .values()
        .flat_map(|s| s.at.iter().map(|a| a.0))
        .collect();
    asked.sort_unstable();
    asked.dedup();
    let mut out = Vec::new();
    for name in CELLS {
        let Some(cell) = spots.iter().find(|s| s.name == name).map(|s| s.id) else {
            continue;
        };
        for group in GROUPS {
            let of: Vec<&Item<'_>> = items
                .iter()
                .filter(|i| i.fill.cell == cell && i.in_group(group))
                .collect();
            // the trades are those of the account at the run's own delay, of blows of any size
            let held = account(&of, true, Some(taken_of(cell, group, "all")));
            for &ms in &asked {
                let all = rows(&held, cell, stopped, ms)?;
                for (side, sd) in SIDES {
                    let of_side: Vec<Row<'_>> = all
                        .iter()
                        .filter(|r| sd == 0 || r.sd == sd)
                        .copied()
                        .collect();
                    let part = |keep: &dyn Fn(&Row<'_>) -> bool| -> Vec<Row<'_>> {
                        of_side.iter().filter(|r| keep(r)).copied().collect()
                    };
                    let mut parts = vec![
                        ("all".to_string(), part(&|_| true)),
                        ("touch within 30 ms".to_string(), part(&|r| r.soon)),
                        ("touch later".to_string(), part(&|r| !r.soon)),
                        ("without ten best".to_string(), without_best(&of_side)),
                    ];
                    let months: BTreeSet<u32> = of_side.iter().map(|r| r.month).collect();
                    for m in months {
                        parts.push((format!("month {m}"), part(&|r| r.month == m)));
                    }
                    for (label, rows) in parts {
                        let mut l = Line::new();
                        put(&mut l, "cell", name);
                        put(&mut l, "group", group);
                        put(&mut l, "at_ms", ms);
                        put(&mut l, "side", side);
                        put(&mut l, "part", label);
                        l.append(&mut columns(ctx, &rows));
                        out.push(l);
                    }
                }
            }
        }
    }
    Ok(out)
}
