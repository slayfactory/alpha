//! `book flight --lots`: one cell's lots that the 500 $ deposit takes, at the real price, and the money row of its first grid: the
//! numbers the page of the trades shows (TK-1125). Every number is the table's own (`priced`, `row`), nothing is decided anew.

use super::*;

type Id = (String, String, String, String, String, i8);
/// A position: the engine numbers them per side, a long and a short may share a number.
type Pos = (String, String, String, String, i8);

fn id(t: &Trade) -> Id {
    (
        t.phase.clone(),
        t.job.clone(),
        t.coin.clone(),
        t.pos.clone(),
        t.lot.clone(),
        t.sd,
    )
}

fn pos(t: &Trade) -> Pos {
    (
        t.phase.clone(),
        t.job.clone(),
        t.coin.clone(),
        t.pos.clone(),
        t.sd,
    )
}

/// The average entry of each position by the filled $: (Σ price x $, Σ $); the stop sits `r_pct` of it away.
fn entries(kept: &[&Trade]) -> HashMap<Pos, (f64, f64)> {
    let mut out: HashMap<Pos, (f64, f64)> = HashMap::new();
    for t in kept {
        let e = out.entry(pos(t)).or_default();
        e.0 += t.p_in * t.filled;
        e.1 += t.filled;
    }
    out
}

/// The exit price behind `real`: the walk's own, else the model's moved by the charge of an unknown exit; a netted lot keeps the model's.
fn exit_px(l: &Lot, gap: f64) -> f64 {
    let t = &l.trade;
    if l.netted() {
        return t.p_out;
    }
    match (l.walk, l.beside.px) {
        (Some(_), Some(px)) => px,
        (Some(r), None) => t.p_in * (1.0 + f64::from(t.sd) * (r + (MAKER_BPS + TAKER_BPS) * 1e-4)),
        (None, _) => t.p_out - f64::from(t.sd) * gap * t.p_in,
    }
}

pub(super) fn write(
    ctx: &Ctx,
    own: &[&Lot],
    gaps: &BTreeMap<usize, f64>,
    any: f64,
    runs: &[PathBuf],
    dir: &Path,
) -> Result<()> {
    ensure!(!own.is_empty(), "--lots-cell: the cell has no lot");
    let mut stops = Stops::new();
    for run in runs {
        stops.extend(read_stops(&run.join("rr-lots.tsv"))?);
    }
    let by: HashMap<Id, &Lot> = own.iter().map(|l| (id(&l.trade), *l)).collect();
    let real = priced(own, Price::Real, gaps, any);
    let kept = taken(&real, 0);
    let entry = entries(&kept);
    let mut lines = Vec::new();
    for t in &kept {
        let l = by
            .get(&id(t))
            .with_context(|| format!("{} {}: a kept lot without its source", t.coin, t.t_in))?;
        let gap = gaps.get(&band_of(l.said.day_usd)).copied().unwrap_or(any);
        let stop = stops
            .get(&(
                l.cell,
                t.phase.clone(),
                t.job.clone(),
                t.coin.clone(),
                t.pos.clone(),
                t.sd,
                t.t_in,
            ))
            .zip(entry.get(&pos(t)))
            .map_or(f64::NAN, |(r, &(pv, v))| {
                pv / v * (1.0 - f64::from(t.sd) * r / 100.0)
            });
        let mut line = Line::new();
        put(&mut line, "cell", l.cell);
        put(&mut line, "phase", &t.phase);
        put(&mut line, "job", &t.job);
        put(&mut line, "coin", &t.coin);
        put(&mut line, "pos", &t.pos);
        put(&mut line, "lot", &t.lot);
        put(&mut line, "sd", t.sd);
        put(&mut line, "t_in_ms", t.t_in);
        put(&mut line, "t_out_ms", t.t_out);
        put(&mut line, "how", t.how);
        put(&mut line, "p_in", t.p_in);
        put(&mut line, "p_out_model", l.trade.p_out);
        put(&mut line, "p_out", exit_px(l, gap));
        put(&mut line, "exit_known", u8::from(l.walk.is_some()));
        put(&mut line, "size_usd", t.size);
        put(&mut line, "net_model", l.trade.net);
        put(&mut line, "net_real", t.net);
        put(&mut line, "usd_model", t.size * l.trade.net);
        put(&mut line, "usd_real", usd_of(t));
        put(&mut line, "mfe_bps", t.mfe * 1e4);
        put(&mut line, "mae_bps", t.mae * 1e4);
        put(&mut line, "stop_px", stop);
        put(&mut line, "t_arrive_ms", l.order.t_order);
        put(&mut line, "order_px", l.order.price);
        put(&mut line, "rejected", l.order.rejected);
        put(&mut line, "old_ext", u8::from(l.order.old_ext));
        put(&mut line, "max1s_pct", l.order.max1s);
        lines.push(line);
    }

    // the first grid alone, as the table's row but for one grid
    let one = Ctx {
        grids: 1.0,
        first: ctx.first,
        blocks: ctx.blocks,
        draws: ctx.draws,
        seed: ctx.seed,
    };
    let mut rows = Vec::new();
    for price in [Price::Real, Price::Model] {
        let mut trades = priced(own, price, gaps, any);
        trades.retain(|t| t.phase == "0");
        for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
            let mut line = Line::new();
            put(&mut line, "grid", 0);
            put(&mut line, "price", price.word());
            put(&mut line, "side", side);
            line.extend(row(&one, &trades, None, None, sd));
            rows.push(line);
        }
    }

    std::fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
    for (name, lines) in [("lots.tsv", &lines), ("grid0.tsv", &rows)] {
        let p = dir.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))?;
    }
    println!(
        "book flight --lots: {} kept lots -> {}",
        lines.len(),
        dir.display()
    );
    Ok(())
}

#[cfg(test)]
#[path = "flight_lots_tests.rs"]
mod tests;
