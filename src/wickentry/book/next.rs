//! TK-1125, the tables of the next extreme (`wx`, PS-1495 / PS-1503): what `book flight` does not cover. Sets = every cell's lots, and the second lots alone of a `wx=12` cell. Price = the model, the walk capped at the tape, at our own side's
//! print, at the first book after the exit; `R` of a lot = its result over its stop distance (`rr-lots.tsv`), its band by a bootstrap of coin-days (GMT+4) with the grids inside one. Cuts = sides, months, the coin's price step, the reader's classes and
//! wave, the engine's coin list, without the best coin, without the ten best trades, without the waves of the site book. `deposit.tsv`: one 500 $ deposit a grid with the first lots, and the first lots the second ones push out. No verdict.
//! $ and counts are a grid's (the sum of the grids over their number).

use std::collections::HashSet;

use super::*;

/// The rung of a second lot of `wx=12` in `fills.tsv`.
const SECOND_RUNG: &str = "102";
const DRAWS: usize = 5_000;
/// `ticks.tsv` of a block: the coin's price step of a UTC day.
type Steps = HashMap<(String, i64), f64>;
/// `rr-lots.tsv`: the stop distance of a lot, a fraction; key = (cell, phase, job, coin, pos, `t_in`).
type Stops = HashMap<(u32, String, String, String, String, i64), f64>;

pub struct NextArgs {
    /// the reader's `events.tsv`
    pub events: PathBuf,
    /// the context directory, `<block>/ticks.tsv` in it
    pub ctx: PathBuf,
}

/// What the reader's event says of a blow.
#[derive(Clone, Debug, Default, PartialEq)]
struct Event {
    class: &'static str,
    wave: &'static str,
    on_list: bool,
    site: bool,
}

/// The four classes of the approach (both moves signed the blow's way, %).
fn class_of(m1: f64, h1: f64) -> &'static str {
    match (m1 >= 3.0, h1 >= 15.0) {
        _ if !m1.is_finite() || !h1.is_finite() => "unknown",
        (false, false) => "ordinary",
        (false, true) => "strong",
        (true, false) => "wild",
        (true, true) => "wild+strong",
    }
}

fn wave_of(n: u32) -> &'static str {
    match n {
        0 => "0",
        1 => "1",
        2 => "2",
        _ => "3+",
    }
}

/// The band of the coin's price step, % of the entry price.
fn step_band(step: Option<f64>, price: f64) -> &'static str {
    match step.map(|s| s / price * 100.0) {
        None => "unknown",
        Some(x) if x < 0.01 => "<0.01",
        Some(x) if x < 0.03 => "0.01-0.03",
        Some(x) if x < 0.1 => "0.03-0.1",
        Some(_) => ">=0.1",
    }
}

/// One lot at one price.
#[derive(Clone, Debug)]
struct One {
    coin: String,
    day: i64,
    month: String,
    sd: i8,
    usd: f64,
    model_usd: f64,
    r: f64,
    step: &'static str,
    ev: Event,
}

fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The mean of `R` over the lots, its standard error and 95 % band by a bootstrap of coin-days, and the share of draws at or below 0.
fn boot(lots: &[&One], draws: usize, seed: u64) -> [f64; 5] {
    let mut by: BTreeMap<(&str, i64), (f64, f64)> = BTreeMap::new();
    for l in lots.iter().filter(|l| l.r.is_finite()) {
        let c = by.entry((l.coin.as_str(), l.day)).or_default();
        c.0 += l.r;
        c.1 += 1.0;
    }
    let cl: Vec<(f64, f64)> = by.into_values().collect();
    let (sum, n) = cl.iter().fold((0.0, 0.0), |a, c| (a.0 + c.0, a.1 + c.1));
    if cl.is_empty() || draws < 2 {
        return [f64::NAN; 5];
    }
    let mut state = seed;
    let k = u64::try_from(cl.len()).unwrap_or(1);
    let mut means: Vec<f64> = (0..draws)
        .map(|_| {
            let (mut s, mut m) = (0.0, 0.0);
            for _ in 0..cl.len() {
                let i = usize::try_from(next_random(&mut state) % k).unwrap_or(0);
                let c = cl.get(i).copied().unwrap_or_default();
                s += c.0;
                m += c.1;
            }
            s / m
        })
        .collect();
    means.sort_by(f64::total_cmp);
    let at = |q: usize| {
        means
            .get(q * (draws - 1) / 1000)
            .copied()
            .unwrap_or(f64::NAN)
    };
    let mid = means.iter().sum::<f64>() / float(draws);
    let var = means.iter().map(|x| (x - mid) * (x - mid)).sum::<f64>() / float(draws - 1);
    let low = means.iter().filter(|&&x| x <= 0.0).count();
    [
        sum / n,
        var.sqrt(),
        at(25),
        at(975),
        float(low) / float(draws),
    ]
}

/// The lots without the coin with the largest sum, and its name and sum.
fn without_best<'a>(lots: &[&'a One]) -> (Vec<&'a One>, String, f64) {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for l in lots {
        *by.entry(l.coin.as_str()).or_default() += l.usd;
    }
    let best = by
        .iter()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(c, v)| ((*c).to_string(), *v));
    let (coin, sum) = best.unwrap_or_default();
    let rest = lots.iter().copied().filter(|l| l.coin != coin).collect();
    (rest, coin, sum)
}

/// The lots without the `n` largest results (`n` a grid's ten times the grids).
fn without_top<'a>(lots: &[&'a One], n: usize) -> Vec<&'a One> {
    let mut all: Vec<&One> = lots.to_vec();
    all.sort_by(|a, b| b.usd.total_cmp(&a.usd));
    all.into_iter().skip(n).collect()
}

fn line(
    set: &str,
    price: &str,
    side: &str,
    cut: &str,
    lots: &[&One],
    grids: f64,
    seed: u64,
) -> Line {
    let mut l = Line::new();
    put(&mut l, "set", set);
    put(&mut l, "price", price);
    put(&mut l, "side", side);
    put(&mut l, "cut", cut);
    let n = float(lots.len());
    let usd: f64 = lots.iter().map(|x| x.usd).sum();
    let model: f64 = lots.iter().map(|x| x.model_usd).sum();
    let wins: Vec<f64> = lots.iter().map(|x| x.usd).filter(|&v| v > 0.0).collect();
    let losses: Vec<f64> = lots.iter().map(|x| x.usd).filter(|&v| v <= 0.0).collect();
    num(&mut l, "lots", n / grids);
    num(&mut l, "usd", usd / grids);
    num(&mut l, "usd_a_lot", usd / n);
    let [r, se, lo, hi, p] = boot(lots, DRAWS, seed);
    num(&mut l, "r_2.8se", 2.8 * se);
    num(&mut l, "r_mean", r);
    num(&mut l, "r_lo", lo);
    num(&mut l, "r_hi", hi);
    num(&mut l, "p_at_or_below_0", p);
    num(&mut l, "wins", float(wins.len()) / grids);
    num(&mut l, "win_share", float(wins.len()) / n);
    num(&mut l, "win_over_loss", mean(&wins) / -mean(&losses));
    num(
        &mut l,
        "worst_usd",
        lots.iter().map(|x| x.usd).fold(f64::NAN, f64::min),
    );
    num(&mut l, "model_usd", model / grids);
    put(
        &mut l,
        "above_model",
        u8::from(price != "model" && usd > model + 1e-6),
    );
    l
}

fn read_events(path: &Path) -> Result<HashMap<(String, i8, i64), Event>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        ["sym", "sd", "t_blow", "m1", "h1", "wave", "on_list", "site"],
    )?;
    let mut out = HashMap::new();
    for l in lines {
        let l = l?;
        let [sym, sd, t, m1, h1, wave, on_list, site] = tsv::fields(&l, &at)?;
        let of = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        out.insert(
            (sym.to_string(), tsv::parse(sd)?, tsv::parse(t)?),
            Event {
                class: class_of(of(m1), of(h1)),
                wave: wave.parse().map_or("unknown", wave_of),
                on_list: on_list == "1",
                site: site == "1",
            },
        );
    }
    Ok(out)
}

fn read_steps(ctx: &Path) -> Result<Steps> {
    let mut out = Steps::new();
    for block in std::fs::read_dir(ctx).with_context(|| format!("read {}", ctx.display()))? {
        let file = block?.path().join("ticks.tsv");
        if !file.exists() {
            continue;
        }
        let text = std::fs::read_to_string(&file)?;
        for l in text.lines() {
            let mut f = l.split('\t');
            if let (Some(c), Some(d), Some(s)) = (f.next(), f.next(), f.next()) {
                if let (Ok(d), Ok(s)) = (d.parse(), s.parse()) {
                    out.insert((c.to_string(), d), s);
                }
            }
        }
    }
    ensure!(!out.is_empty(), "no price step under {}", ctx.display());
    Ok(out)
}

fn read_stops(runs: &[PathBuf]) -> Result<Stops> {
    let mut out = Stops::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("rr-lots.tsv"))?;
        let at = tsv::places(
            &head,
            ["cell", "phase", "job", "coin", "pos", "t_in_ms", "r_pct"],
        )?;
        for l in lines {
            let l = l?;
            let [cell, phase, job, coin, pos, t_in, r] = tsv::fields(&l, &at)?;
            let r: f64 = tsv::parse(r)?;
            out.insert(
                (
                    tsv::parse(cell)?,
                    phase.into(),
                    job.into(),
                    coin.into(),
                    pos.into(),
                    tsv::parse(t_in)?,
                ),
                r / 100.0,
            );
        }
    }
    Ok(out)
}

const PRICES: [(Price, &str); 4] = [
    (Price::Model, "model"),
    (Price::Tape, "tape_cap"),
    (Price::Own, "own_cap"),
    (Price::After, "after_book"),
];

/// The second lots of `wx=12` by `fills.tsv`; key = (cell, phase, job, coin, pos, lot).
type Seconds = HashSet<(u32, String, String, String, String, String)>;

fn read_seconds(runs: &[PathBuf]) -> Result<Seconds> {
    let mut out = Seconds::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("fills.tsv"))?;
        let at = tsv::places(
            &head,
            ["cell", "phase", "job", "coin", "pos", "lot", "rung"],
        )?;
        for l in lines {
            let l = l?;
            let [cell, phase, job, coin, pos, lot, rung] = tsv::fields(&l, &at)?;
            if rung == SECOND_RUNG {
                out.insert((
                    tsv::parse(cell)?,
                    phase.into(),
                    job.into(),
                    coin.into(),
                    pos.into(),
                    lot.into(),
                ));
            }
        }
    }
    Ok(out)
}

struct Facts {
    events: HashMap<(String, i8, i64), Event>,
    steps: Steps,
    stops: Stops,
}

/// The lots of one set at one price; a lot the book refuses is left out, as in `book flight`.
fn ones(lots: &[&Lot], price: Price, gaps: &Charges, facts: &Facts) -> Vec<One> {
    lots.iter()
        .filter_map(|l| {
            let t = priced(&[l], price, gaps).pop()?;
            let model = usd_of(&l.trade);
            let key = (
                l.cell,
                t.phase.clone(),
                t.job.clone(),
                t.coin.clone(),
                t.pos.clone(),
                t.t_in,
            );
            let stop = facts.stops.get(&key).copied().unwrap_or(f64::NAN);
            let ev = facts
                .events
                .get(&(t.coin.clone(), t.sd, l.order.t_blow))
                .cloned()
                .unwrap_or(Event {
                    class: "no event",
                    wave: "no event",
                    ..Event::default()
                });
            Some(One {
                day: (t.t_in + GMT4).div_euclid(DAY_MS),
                month: chrono::DateTime::from_timestamp_millis(t.t_in + GMT4)
                    .map_or_else(String::new, |d| d.format("%Y-%m").to_string()),
                sd: t.sd,
                usd: usd_of(&t),
                model_usd: model,
                r: t.net / stop,
                step: step_band(
                    facts
                        .steps
                        .get(&(t.coin.clone(), t.t_in.div_euclid(DAY_MS)))
                        .copied(),
                    t.p_in,
                ),
                ev,
                coin: t.coin,
            })
        })
        .collect()
}

/// Every cut of one set at one price and side.
fn cuts(set: &str, price: &str, side: &str, all: &[&One], grids: usize, seed: u64) -> Vec<Line> {
    let g = float(grids);
    let mut out = vec![line(set, price, side, "all", all, g, seed)];
    let mut by: BTreeMap<String, Vec<&One>> = BTreeMap::new();
    for &l in all {
        for k in [
            format!("month {}", l.month),
            format!("step {}", l.step),
            format!("class {}", l.ev.class),
            format!("wave {}", l.ev.wave),
            format!("list {}", if l.ev.on_list { "on" } else { "off" }),
        ] {
            by.entry(k).or_default().push(l);
        }
    }
    for (cut, lots) in by {
        out.push(line(set, price, side, &cut, &lots, g, seed));
    }
    let (rest, coin, _) = without_best(all);
    out.push(line(
        set,
        price,
        side,
        &format!("without best coin {coin}"),
        &rest,
        g,
        seed,
    ));
    let rest = without_top(all, 10 * grids);
    out.push(line(set, price, side, "without ten best", &rest, g, seed));
    let rest: Vec<&One> = all.iter().copied().filter(|l| !l.ev.site).collect();
    out.push(line(set, price, side, "without site waves", &rest, g, seed));
    out
}

type Place = (String, String, i64, i8);

fn place(t: &Trade) -> Place {
    (t.phase.clone(), t.coin.clone(), t.t_in, t.sd)
}

/// One deposit a grid over all lots of a cell; `alone` = the cell of the first lots beside it (`wx=12` against `wx=1`).
fn deposit(
    ctx: &Ctx,
    label: &str,
    price: (Price, &str),
    both: &[&Lot],
    alone: &[&Lot],
    gaps: &Charges,
) -> Vec<Line> {
    let trades = priced(both, price.0, gaps);
    let first = priced(alone, price.0, gaps);
    let held: HashSet<Place> = trades.iter().filter(|t| t.taken).map(place).collect();
    let mut out = Vec::new();
    for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
        let mut l = Line::new();
        put(&mut l, "label", label);
        put(&mut l, "price", price.1);
        put(&mut l, "side", side);
        l.extend(row(ctx, &trades, None, None, sd));
        // the first lots the deposit took without the second ones and does not take with them
        let lost: Vec<&Trade> = taken(&first, sd)
            .into_iter()
            .filter(|t| !held.contains(&place(t)))
            .collect();
        num(&mut l, "first_lots_pushed_out", ctx.per_grid(lost.len()));
        num(
            &mut l,
            "their_usd",
            lost.iter().map(|t| usd_of(t)).sum::<f64>() / ctx.grids,
        );
        out.push(l);
    }
    out
}

pub(super) fn write(
    args: &FlightArgs,
    next: &NextArgs,
    lots: &[Lot],
    cells: &[Cell],
    gaps: &Charges,
    ctx: &Ctx,
    grids: usize,
) -> Result<()> {
    let facts = Facts {
        events: read_events(&next.events)?,
        steps: read_steps(&next.ctx)?,
        stops: read_stops(&args.runs)?,
    };
    let seconds = read_seconds(&args.runs)?;
    let of = |id: u32| -> Vec<&Lot> { lots.iter().filter(|l| l.cell == id).collect() };
    let (mut table_lines, mut deposit_lines) = (Vec::new(), Vec::new());
    for c in cells {
        let own = of(c.id);
        let second: Vec<&Lot> = own
            .iter()
            .copied()
            .filter(|l| {
                let t = &l.trade;
                seconds.contains(&(
                    l.cell,
                    t.phase.clone(),
                    t.job.clone(),
                    t.coin.clone(),
                    t.pos.clone(),
                    t.lot.clone(),
                ))
            })
            .collect();
        for (set, set_lots) in [
            (c.label.clone(), &own),
            (format!("{} second", c.label), &second),
        ] {
            if set_lots.is_empty() {
                continue;
            }
            for (price, word) in PRICES {
                let at = ones(set_lots, price, gaps, &facts);
                for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
                    let side_lots: Vec<&One> =
                        at.iter().filter(|l| sd == 0 || l.sd == sd).collect();
                    table_lines.extend(cuts(&set, word, side, &side_lots, grids, args.seed));
                }
            }
        }
        for price in PRICES {
            deposit_lines.extend(deposit(ctx, &c.label, price, &own, &of(c.base), gaps));
        }
    }
    for (name, lines) in [("next.tsv", &table_lines), ("deposit.tsv", &deposit_lines)] {
        let p = args.out.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(coin: &str, day: i64, usd: f64, r: f64) -> One {
        One {
            coin: coin.into(),
            day,
            month: "2026-10".into(),
            sd: -1,
            usd,
            model_usd: usd,
            r,
            step: "<0.01",
            ev: Event::default(),
        }
    }

    #[test]
    fn the_classes_the_wave_and_the_step_bands_are_the_protocols() {
        let c = [(2.9, 14.9), (2.9, 15.0), (3.0, 14.9), (3.0, 15.0)].map(|(m, h)| class_of(m, h));
        assert_eq!(c, ["ordinary", "strong", "wild", "wild+strong"]);
        assert_eq!(class_of(f64::NAN, 1.0), "unknown");
        assert_eq!([0, 1, 2, 9].map(wave_of), ["0", "1", "2", "3+"]);
        let bands = [0.000_05, 0.000_2, 0.000_5, 0.002].map(|s| step_band(Some(s), 1.0));
        assert_eq!(bands, ["<0.01", "0.01-0.03", "0.03-0.1", ">=0.1"]);
        assert_eq!(step_band(None, 1.0), "unknown");
    }

    #[test]
    fn the_band_of_r_draws_coin_days_and_keeps_their_lots_together() {
        // two coin-days: one of three lots at +1 R, one of one lot at -1 R; the mean is over the lots
        let lots = [
            one("A", 1, 5.0, 1.0),
            one("A", 1, 5.0, 1.0),
            one("A", 1, 5.0, 1.0),
            one("B", 1, -5.0, -1.0),
        ];
        let refs: Vec<&One> = lots.iter().collect();
        let [r, se, lo, hi, p] = boot(&refs, 2_000, 7);
        assert!((r - 0.5).abs() < 1e-12);
        assert!(se > 0.5 && (lo, hi) == (-1.0, 1.0));
        // only the draw of B twice is at or below 0: a quarter of the draws
        assert!((p - 0.25).abs() < 0.05, "{p}");
        assert!(boot(&[], 2_000, 7).iter().all(|x| x.is_nan()));
    }

    #[test]
    fn the_best_coin_is_the_one_of_the_largest_sum_and_the_top_trades_go_by_their_own_result() {
        let lots = [
            one("A", 1, 4.0, 1.0),
            one("A", 2, 4.0, 1.0),
            one("B", 1, 6.0, 1.0),
            one("C", 1, -1.0, -1.0),
        ];
        let refs: Vec<&One> = lots.iter().collect();
        let (rest, coin, sum) = without_best(&refs);
        assert_eq!((rest.len(), coin.as_str(), sum), (2, "A", 8.0));
        let rest: Vec<f64> = without_top(&refs, 2).iter().map(|l| l.usd).collect();
        assert_eq!(rest, [4.0, -1.0]);
    }
}
