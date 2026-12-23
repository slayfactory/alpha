//! `book flight --lots`: one cell's lots that the 500 $ deposit takes, at the real price (`--lots-own`: at our own side's), and the
//! money rows: the first grid (`grid0.tsv`) and the mean of all grids (`grids.tsv`): the numbers the page of the trades shows
//! (TK-1125). `--lots-step-under` leaves the deposit only the lots of a fine price step. Every number is the table's own (`priced`,
//! `row`), nothing is decided anew.

use super::*;

#[path = "flight_reinvest.rs"]
mod reinvest;

use reinvest::{fill_key, Plan, Rule, Sized};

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

/// (coin, UTC day since 1970) -> the price step.
type Steps = HashMap<(String, i64), f64>;

fn read_steps(files: &[PathBuf]) -> Result<Steps> {
    let mut out = Steps::new();
    for p in files {
        let text = std::fs::read_to_string(p).with_context(|| format!("read {}", p.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(sym), Some(day), Some(step)) = (f.next(), f.next(), f.next()) else {
                anyhow::bail!("{}: not `sym day step`: {line}", p.display());
            };
            out.insert((sym.to_string(), tsv::parse(day)?), tsv::parse(step)?);
        }
    }
    Ok(out)
}

/// The step of the day before (else of the day's own) is under `cut` of the price; no step = not under. The day's own step is read
/// from the prints of the whole day, also those after the blow, so it only stands in where there is no day before.
fn step_under(steps: &Steps, coin: &str, day: i64, price: f64, cut: f64) -> bool {
    steps
        .get(&(coin.to_string(), day - 1))
        .or_else(|| steps.get(&(coin.to_string(), day)))
        .is_some_and(|s| s / price < cut)
}

/// The exit price behind `--lots-own`: the own side's where the book has one, else the real one.
fn own_px(l: &Lot, gap: f64) -> f64 {
    match (l.beside.own, l.beside.px) {
        (Some(own), Some(_)) if !l.netted() => own,
        _ => exit_px(l, gap),
    }
}

pub(super) fn write(
    ctx: &Ctx,
    cell: &[&Lot],
    gaps: &Charges,
    args: &FlightArgs,
    dir: &Path,
) -> Result<()> {
    let steps = read_steps(&args.lots_ticks)?;
    let own: Vec<&Lot> = cell
        .iter()
        .copied()
        .filter(|l| {
            args.lots_step_under.is_none_or(|cut| {
                let day = l.order.t_blow.div_euclid(DAY_MS);
                step_under(&steps, &l.trade.coin, day, l.trade.p_in, cut)
            })
        })
        .collect();
    let own = own.as_slice();
    ensure!(!own.is_empty(), "--lots-cell: the cell has no lot");
    let shown = if args.lots_own {
        Price::Own
    } else {
        Price::Real
    };
    let mut stops = Stops::new();
    for run in &args.runs {
        stops.extend(read_stops(&run.join("rr-lots.tsv"))?);
    }
    let by: HashMap<Id, &Lot> = own.iter().map(|l| (id(&l.trade), *l)).collect();
    let by_id: HashMap<reinvest::FillKey, &Lot> =
        own.iter().map(|l| (fill_key(&l.trade), *l)).collect();
    let caps = match args.reinvest {
        Some(_) => reinvest::read_caps(&args.runs)?,
        None => HashMap::new(),
    };
    // the trades at a price, granted: by the fixed deposit, or sized by the deposit of the moment
    let granted = |price: Price, free: bool| -> Result<(Vec<Trade>, Vec<Sized>)> {
        let mut trades = priced_raw(own, price, gaps);
        let mut plans = Vec::with_capacity(trades.len());
        for t in &trades {
            let l = by_id
                .get(&fill_key(t))
                .with_context(|| format!("{} {}: a lot without its source", t.coin, t.t_in))?;
            let r_pct = *stops
                .get(&(
                    l.cell,
                    t.phase.clone(),
                    t.job.clone(),
                    t.coin.clone(),
                    t.pos.clone(),
                    t.sd,
                    t.t_in,
                ))
                .with_context(|| format!("{} {}: a lot without its stop", t.coin, t.t_in))?;
            let m_usd = match args.reinvest {
                Some(_) => *caps.get(&fill_key(t)).with_context(|| {
                    format!("{} {}: a lot without its matching $", t.coin, t.t_in)
                })?,
                None => f64::NAN,
            };
            plans.push(Plan {
                r_pct,
                m_usd,
                model_net: l.trade.net,
            });
        }
        let sized = match args.reinvest {
            Some(r) => {
                let rule = Rule {
                    lev: r.lev,
                    frozen: r.frozen,
                    free,
                    ceil: r.ceil,
                };
                reinvest::size(&mut trades, &plans, rule)
            }
            None => {
                grant_within(&mut trades, args.power);
                plans
                    .iter()
                    .map(|p| Sized {
                        dep: DEPOSIT,
                        planned: reinvest::planned(DEPOSIT, args.power / DEPOSIT, p.r_pct),
                        model_net: p.model_net,
                    })
                    .collect()
            }
        };
        Ok((trades, sized))
    };
    let (at, sized) = granted(shown, false)?;
    let size_of_fill: HashMap<reinvest::FillKey, Sized> =
        at.iter().map(fill_key).zip(sized.iter().copied()).collect();
    let kept = taken(&at, 0);
    let entry = entries(&kept);
    let mut lines = Vec::new();
    for t in &kept {
        let l = by
            .get(&id(t))
            .with_context(|| format!("{} {}: a kept lot without its source", t.coin, t.t_in))?;
        let gap = gaps.at(l);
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
        put(
            &mut line,
            "p_out",
            if args.lots_own {
                own_px(l, gap)
            } else {
                exit_px(l, gap)
            },
        );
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
        let s = size_of_fill
            .get(&fill_key(t))
            .with_context(|| format!("{} {}: a kept lot without its size", t.coin, t.t_in))?;
        put(&mut line, "planned_usd", s.planned);
        put(&mut line, "dep_usd", s.dep);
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
    let mut all = Vec::new();
    for price in [shown, Price::Model] {
        let (mut trades, _) = granted(price, false)?;
        for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
            let mut line = Line::new();
            put(&mut line, "price", price.word());
            put(&mut line, "side", side);
            line.extend(row(ctx, &trades, None, None, sd));
            all.push(line);
        }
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

    let moving = args.reinvest.is_some_and(|r| !r.frozen);
    let mut money = Vec::new();
    for (word, price, free) in [
        (shown.word(), shown, false),
        ("model", Price::Model, false),
        ("free", shown, true),
    ] {
        if free && args.reinvest.is_none() {
            continue;
        }
        let (trades, sized) = granted(price, free)?;
        let kept: Vec<(&Trade, Sized)> = trades.iter().zip(sized).filter(|x| x.0.taken).collect();
        for mut line in reinvest::stats(&kept, moving) {
            line.insert(0, ("price".to_string(), word.to_string()));
            money.push(line);
        }
    }

    std::fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
    if args.reinvest.is_some() {
        let sizes: HashMap<reinvest::FillKey, f64> =
            at.iter().map(|t| (fill_key(t), t.size)).collect();
        let moved = reinvest::write_next(&args.runs, dir, &sizes)?;
        println!("book flight --lots: the largest move of a size {moved:.4} $");
    }
    for (name, lines) in [
        ("lots.tsv", &lines),
        ("grid0.tsv", &rows),
        ("grids.tsv", &all),
        ("money.tsv", &money),
    ] {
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
