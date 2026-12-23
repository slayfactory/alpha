//! Leverage and reinvestment of `book flight --lots` (TK-1125, В-364). With `--reinvest-lev L` the size of a lot follows the deposit at
//! its open: it risks `L` % of that deposit at its stop (both fees in), the order is at most `L` x the deposit and at most the $ that traded
//! against it in its second (`fills-cap.tsv`, `m_in_usd`), shared with the earlier lots of the same coin and side of that second; it is
//! taken only while the open lots stay within `L` x the deposit, and closed lots move the deposit. A size depends on earlier results only,
//! but the exit price depends on the size: the caller walks the new sizes through the book again until none moves (`next/<n>/fills.tsv`).
//! `stats` is the money of any set of kept lots, with a fixed or a moving deposit.

use super::*;

/// The fill cap's window, ms: lots of a coin and side this close share the prints.
const SHARE_MS: i64 = 1000;
const DAYS: usize = 79;

/// What a lot's size is planned from.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plan {
    /// the stop's distance, % of the price
    pub r_pct: f64,
    /// the $ that traded against the order in its second (NaN = not known: no cap)
    pub m_usd: f64,
    /// the lot's result at the engine's own price, a fraction of the size (the exit's book is counted against it)
    pub model_net: f64,
}

/// What a lot was sized with.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sized {
    /// the deposit at the open
    pub dep: f64,
    /// the order's $ before the market's cap
    pub planned: f64,
    pub model_net: f64,
}

/// The order of a lot that risks `lev` % of `dep` at a stop `r_pct` away, at most `lev` x `dep`.
pub(super) fn planned(dep: f64, lev: f64, r_pct: f64) -> f64 {
    let lost = r_pct / 100.0 + (MAKER_BPS + TAKER_BPS) * 1e-4;
    (lev * dep * 0.01 / lost).min(lev * dep)
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rule {
    pub lev: f64,
    /// the deposit stays 500 $ (the gate: the engine's own sizes must come back)
    pub frozen: bool,
    /// no market cap (the plain multiplication beside)
    pub free: bool,
    /// the ceiling of one order, $ (infinite = none)
    pub ceil: f64,
}

/// Sizes every lot and marks the taken ones; `trades` in the deposit's order (grid, fill time, coin, job, pos), `plans` aligned.
pub(super) fn size(trades: &mut [Trade], plans: &[Plan], rule: Rule) -> Vec<Sized> {
    let mut out = Vec::with_capacity(trades.len());
    let mut grid = String::new();
    let mut dep = DEPOSIT;
    // (exit time, $ held, $ result)
    let mut open: Vec<(i64, f64, f64)> = Vec::new();
    // (fill time, coin, side, $)
    let mut recent: Vec<(i64, String, i8, f64)> = Vec::new();
    for (t, p) in trades.iter_mut().zip(plans) {
        if t.phase != grid {
            grid.clone_from(&t.phase);
            dep = DEPOSIT;
            open.clear();
            recent.clear();
        }
        open.retain(|h| {
            let closed = h.0 <= t.t_in;
            if closed {
                dep += h.2;
            }
            !closed
        });
        recent.retain(|h| t.t_in - h.0 < SHARE_MS);
        let d = if rule.frozen { DEPOSIT } else { dep.max(0.0) };
        let want = planned(d, rule.lev, p.r_pct).min(rule.ceil);
        let used: f64 = recent
            .iter()
            .filter(|h| h.1 == t.coin && h.2 == t.sd)
            .map(|h| h.3)
            .sum();
        let cap = if rule.free || p.m_usd.is_nan() {
            f64::INFINITY
        } else {
            (p.m_usd - used).max(0.0)
        };
        let got = want.min(cap);
        let held: f64 = open.iter().map(|h| h.1).sum();
        t.size = got;
        t.filled = got;
        t.taken = got > 1e-9 && held + got <= rule.lev * d + 1e-9;
        if t.taken {
            open.push((t.t_out, got, got * t.net));
            recent.push((t.t_in, t.coin.clone(), t.sd, got));
        }
        out.push(Sized {
            dep: d,
            planned: want,
            model_net: p.model_net,
        });
    }
    out
}

/// The money of the kept lots, a line a grid; `moving` = the deposit moves with the closed lots (percent of the running one), else 500 $.
pub(super) fn stats(kept: &[(&Trade, Sized)], moving: bool) -> Vec<Line> {
    let mut grids: BTreeMap<&str, Vec<(&Trade, Sized)>> = BTreeMap::new();
    for &(t, s) in kept {
        grids.entry(t.phase.as_str()).or_default().push((t, s));
    }
    grids
        .iter()
        .map(|(grid, v)| {
            let mut by_exit = v.clone();
            by_exit.sort_by_key(|x| x.0.t_out);
            let usd = |t: &Trade| t.size * t.net;
            let (mut dep, mut top) = (DEPOSIT, DEPOSIT);
            let (mut dd_pct, mut dd_usd) = (0.0f64, 0.0f64);
            let mut day_usd = vec![0.0; DAYS];
            // month -> (deposit at its start, $)
            let mut months: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
            for (t, _) in &by_exit {
                let u = usd(t);
                let m = months.entry(month_of(t.t_out)).or_insert((dep, 0.0));
                m.1 += u;
                let d = (t.t_out + GMT4).div_euclid(DAY_MS) - FIRST_DAY;
                let d = usize::try_from(d).unwrap_or(0).min(DAYS - 1);
                if let Some(x) = day_usd.get_mut(d) {
                    *x += u;
                }
                dep += u;
                top = top.max(dep);
                dd_usd = dd_usd.max(top - dep);
                dd_pct = dd_pct.max((top - dep) / if moving { top } else { DEPOSIT } * 100.0);
            }
            let mut run = DEPOSIT;
            let daily: Vec<f64> = day_usd
                .iter()
                .map(|&u| {
                    let r = u / if moving { run } else { DEPOSIT };
                    run += u;
                    r
                })
                .collect();
            let avg = mean(&daily);
            let var = daily.iter().map(|x| (x - avg).powi(2)).sum::<f64>()
                / f64_from_i64(i64::try_from(DAYS).unwrap_or(1) - 1);
            let wins: Vec<f64> = v.iter().map(|x| usd(x.0)).filter(|&u| u > 0.0).collect();
            let losses: Vec<f64> = v.iter().map(|x| usd(x.0)).filter(|&u| u <= 0.0).collect();
            let of_dep = |x: &(&Trade, Sized), u: f64| u / x.1.dep * 100.0;
            // the largest $ open at once, and as a multiple of the deposit of that moment
            let (mut peak, mut peak_x) = (0.0f64, 0.0f64);
            for &(t, s) in v {
                let open: f64 = v
                    .iter()
                    .filter(|o| o.0.t_in <= t.t_in && o.0.t_out > t.t_in)
                    .map(|o| o.0.size)
                    .sum();
                peak = peak.max(open);
                peak_x = peak_x.max(open / s.dep);
            }
            let mut l = Line::new();
            put(&mut l, "grid", grid);
            num(&mut l, "end_usd", dep);
            num(&mut l, "gain_pct", (dep - DEPOSIT) / DEPOSIT * 100.0);
            num(&mut l, "dd_usd", dd_usd);
            num(&mut l, "dd_pct", dd_pct);
            num(&mut l, "sharpe", avg / var.sqrt() * 365.0f64.sqrt());
            put(&mut l, "trades", v.len());
            put(&mut l, "won", wins.len());
            num(&mut l, "plus_over_minus", mean(&wins) / -mean(&losses));
            num(
                &mut l,
                "worst_pct",
                v.iter()
                    .map(|x| of_dep(x, usd(x.0)))
                    .fold(f64::NAN, f64::min),
            );
            num(
                &mut l,
                "mfe_pct_dep",
                mean(
                    &v.iter()
                        .map(|x| of_dep(x, x.0.mfe * x.0.size))
                        .collect::<Vec<_>>(),
                ),
            );
            num(
                &mut l,
                "mae_pct_dep",
                mean(
                    &v.iter()
                        .map(|x| of_dep(x, x.0.mae * x.0.size))
                        .collect::<Vec<_>>(),
                ),
            );
            num(
                &mut l,
                "mae_worst_pct_dep",
                v.iter()
                    .map(|x| of_dep(x, x.0.mae * x.0.size))
                    .fold(f64::NAN, f64::min),
            );
            for (name, m) in [("oct", 10u32), ("nov", 11), ("dec", 12)] {
                let got = months.iter().find(|x| x.0 % 100 == m).map(|x| *x.1);
                num(&mut l, format!("{name}_usd"), got.map_or(0.0, |x| x.1));
                num(
                    &mut l,
                    format!("{name}_pct"),
                    got.map_or(0.0, |x| x.1 / if moving { x.0 } else { DEPOSIT } * 100.0),
                );
            }
            for (name, sd) in [("long_usd", 1i8), ("short_usd", -1)] {
                num(
                    &mut l,
                    name,
                    v.iter().filter(|x| x.0.sd == sd).map(|x| usd(x.0)).sum(),
                );
            }
            num(
                &mut l,
                "largest_order_usd",
                v.iter().map(|x| x.0.size).fold(0.0, f64::max),
            );
            num(&mut l, "planned_usd", v.iter().map(|x| x.1.planned).sum());
            num(
                &mut l,
                "unfilled_usd",
                v.iter().map(|x| x.1.planned - x.0.size).sum(),
            );
            // what the kept sizes would have made at the engine's own exit, less what the book pays
            num(
                &mut l,
                "book_usd",
                v.iter().map(|x| x.0.size * (x.1.model_net - x.0.net)).sum(),
            );
            num(&mut l, "peak_open_usd", peak);
            num(&mut l, "peak_open_x_dep", peak_x);
            put(
                &mut l,
                "under_planned",
                v.iter()
                    .filter(|x| x.0.size < x.1.planned * (1.0 - 1e-6))
                    .count(),
            );
            l
        })
        .collect()
}

/// (grid, job, coin, pos, lot, side, fill time)
pub(super) type FillKey = (String, String, String, String, String, i8, i64);

pub(super) fn fill_key(t: &Trade) -> FillKey {
    (
        t.phase.clone(),
        t.job.clone(),
        t.coin.clone(),
        t.pos.clone(),
        t.lot.clone(),
        t.sd,
        t.t_in,
    )
}

/// The matching $ of every lot: `fills-cap.tsv` has no side and no time, so it is read line by line beside its run's `fills.tsv`.
pub(super) fn read_caps(runs: &[PathBuf]) -> Result<HashMap<FillKey, f64>> {
    let mut out = HashMap::new();
    for dir in runs {
        let (head, caps) = tsv::open(&dir.join("fills-cap.tsv"))?;
        let at = tsv::places(&head, ["job", "coin", "pos", "lot", "m_in_usd"])?;
        let (head, fills) = tsv::open(&dir.join("fills.tsv"))?;
        let of = tsv::places(
            &head,
            ["phase", "job", "coin", "pos", "lot", "sd", "t_in_ms"],
        )?;
        let mut caps = caps.into_iter();
        for line in fills {
            let line = line?;
            let [phase, job, coin, pos, lot, sd, t_in] = tsv::fields(&line, &of)?;
            let cap = caps
                .next()
                .with_context(|| format!("{}: fills-cap.tsv is short", dir.display()))??;
            let [j, c, p, l, m] = tsv::fields(&cap, &at)?;
            ensure!(
                (j, c, p, l) == (job, coin, pos, lot),
                "{}: fills-cap.tsv is not the lot of fills.tsv: {cap}",
                dir.display()
            );
            out.insert(
                (
                    phase.into(),
                    job.into(),
                    coin.into(),
                    pos.into(),
                    lot.into(),
                    tsv::parse(sd)?,
                    tsv::parse(t_in)?,
                ),
                m.parse().unwrap_or(f64::NAN),
            );
        }
        ensure!(
            caps.next().is_none(),
            "{}: fills-cap.tsv is long",
            dir.display()
        );
    }
    Ok(out)
}

/// A walk takes no order of 0 $: a lot the market or the deposit leaves nothing is walked at a cent.
const FLOOR_USD: f64 = 0.01;

/// `next/<n>/fills.tsv` (and its parts) of the `n`-th run: the same lots with their new sizes (`size_usd`, `net_usd`), and the largest
/// move of a size among the given lots, $.
pub(super) fn write_next(
    runs: &[PathBuf],
    dir: &Path,
    sizes: &HashMap<FillKey, f64>,
) -> Result<f64> {
    let mut moved = 0.0f64;
    for (n, run) in runs.iter().enumerate() {
        let to = dir.join("next").join(n.to_string());
        std::fs::create_dir_all(&to).with_context(|| format!("create {}", to.display()))?;
        // (the columns of a lot without its time) -> the new size over the old one, for the parts
        let mut ratio: HashMap<[String; 5], f64> = HashMap::new();
        for (name, whole) in [("fills.tsv", true), ("fills-parts.tsv", false)] {
            let from = run.join(name);
            if !whole && !from.exists() {
                continue;
            }
            let (head, lines) = tsv::open(&from)?;
            let of = tsv::places(
                &head,
                ["phase", "job", "coin", "pos", "lot", "sd", "t_in_ms"],
            )?;
            let money = tsv::places(&head, ["net_bps", "net_usd"])?;
            let size_at = head.iter().position(|h| h == "size_usd");
            let usd_at = head.iter().position(|h| h == "net_usd");
            let mut text = head.join("\t");
            if size_at.is_none() {
                text.push_str("\tsize_usd");
            }
            text.push('\n');
            for line in lines {
                let line = line?;
                let [phase, job, coin, pos, lot, sd, t_in] = tsv::fields(&line, &of)?;
                let [bps, usd] = tsv::fields(&line, &money)?;
                let (bps, usd): (f64, f64) = (tsv::parse(bps)?, tsv::parse(usd)?);
                let mut cols: Vec<String> = line.split('\t').map(String::from).collect();
                let old = match size_at.and_then(|i| cols.get(i)) {
                    Some(s) => tsv::parse(s)?,
                    None => {
                        ensure!(
                            bps.abs() > 1e-6,
                            "{}: the size of a lot with a net of 0 is not known: {line}",
                            from.display()
                        );
                        usd / bps * 1e4
                    }
                };
                let id = [phase, job, coin, pos, lot].map(String::from);
                let new = if whole {
                    let key = (
                        phase.to_string(),
                        job.to_string(),
                        coin.to_string(),
                        pos.to_string(),
                        lot.to_string(),
                        tsv::parse(sd)?,
                        tsv::parse(t_in)?,
                    );
                    let new = sizes.get(&key).map_or(old, |&s| {
                        moved = moved.max((s - old).abs());
                        s.max(FLOOR_USD)
                    });
                    ratio.insert(id, new / old);
                    new
                } else {
                    old * ratio.get(&id).copied().unwrap_or(1.0)
                };
                if let Some(c) = usd_at.and_then(|i| cols.get_mut(i)) {
                    *c = (new * bps * 1e-4).to_string();
                }
                match size_at.and_then(|i| cols.get_mut(i)) {
                    Some(c) => *c = new.to_string(),
                    None => cols.push(new.to_string()),
                }
                text.push_str(&cols.join("\t"));
                text.push('\n');
            }
            let p = to.join(name);
            std::fs::write(&p, text).with_context(|| format!("write {}", p.display()))?;
        }
    }
    Ok(moved)
}

#[cfg(test)]
#[path = "flight_reinvest_tests.rs"]
mod tests;
