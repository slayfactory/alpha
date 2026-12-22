//! `book wait`: the tables of the wait before the send (PS-1491, PS-1492): every cell read under the two ties of the arrival ms, the
//! worse of them, the arrival 1 ms later beside, the spread between the ties and the money of the wait against none. Prices, deposit,
//! gaps and bands are `flight`'s. Words as the protocol writes them; the numbers carry them.
//!
//! `--names`: `cell <tab> name <tab> label <tab> base <tab> robot <tab> entry <tab> wait <tab> tie`; `wait` = 0, `whole` or N ms,
//! `tie` = `engine` (the prints of the arrival ms before the order), `after` (after it) or `late` (the arrival 1 ms later). A label of
//! an `after` cell holds `after`; every label holds its `bx`.
//!
//! A child of `flight`: the lots, the prices and the deposit are its.

use super::*;

/// the row of N; `whole` stands beside it
const WAITS: [u32; 6] = [0, 1, 2, 4, 8, 20];
/// «one coin and side inside 10 minutes», ms (`line`'s chain)
const CHAIN_MS: i64 = 600_000;
/// the upper ends of the waits from the arrival to the fill, ms
const FILL_ENDS: [(i64, &str); 4] = [
    (10, "w10"),
    (50, "w50"),
    (1_000, "w1000"),
    (i64::MAX, "later"),
];
const VIEWS: [Price; 4] = [Price::Model, Price::Real, Price::Own, Price::After];
const MAIN: (&str, i64, &str) = ("4pc", 4, "2");

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Group {
    robot: String,
    entry: i64,
}

#[derive(Clone, Debug)]
struct Spec {
    id: u32,
    group: Group,
    wait: String,
    tie: String,
}

/// The trades of one cell at one price, and what the lots say beside them.
struct Read {
    trades: Vec<Trade>,
}

/// The two ties of one wait at one price.
#[derive(Clone, Copy)]
struct Pair<'a> {
    engine: &'a Read,
    after: &'a Read,
}

/// Sums and bands of a pair over the trades `keep` holds.
#[derive(Clone, Copy, Debug)]
struct Sums {
    engine: (f64, f64, f64),
    after: (f64, f64, f64),
    /// the worse of the two sums, its band
    worse: (f64, f64, f64),
    worse_is_after: bool,
    /// |after - engine| and the band of the signed difference
    spread: (f64, f64, f64),
}

fn kept<'a>(r: &'a Read, keep: &dyn Fn(&Trade) -> bool) -> Vec<&'a Trade> {
    taken(&r.trades, 0)
        .into_iter()
        .filter(|t| keep(t))
        .collect()
}

fn sum_band(ctx: &Ctx, t: &[&Trade]) -> (f64, f64, f64) {
    let blocks = blocks_of(ctx, t);
    let (lo, hi, _) = ctx.band(&blocks);
    (blocks.iter().sum(), lo, hi)
}

/// $ of `a` less `b` (2.8 SE, difference, low, high).
fn less(ctx: &Ctx, a: &[&Trade], b: &[&Trade]) -> [f64; 4] {
    let d: Vec<f64> = blocks_of(ctx, a)
        .iter()
        .zip(blocks_of(ctx, b))
        .map(|(x, y)| x - y)
        .collect();
    let (lo, hi, se) = ctx.band(&d);
    [2.8 * se, d.iter().sum(), lo, hi]
}

fn sums(ctx: &Ctx, p: Pair, keep: &dyn Fn(&Trade) -> bool) -> Sums {
    let (e, a) = (kept(p.engine, keep), kept(p.after, keep));
    let (engine, after) = (sum_band(ctx, &e), sum_band(ctx, &a));
    let worse_is_after = after.0 < engine.0;
    let [_, d, lo, hi] = less(ctx, &a, &e);
    Sums {
        engine,
        after,
        worse: if worse_is_after { after } else { engine },
        worse_is_after,
        spread: (d.abs(), lo, hi),
    }
}

/// Is the spread of `n` under half of that of no wait, and the worse sum above zero by its band?
fn steady(n: &Sums, none: &Sums) -> bool {
    n.spread.0 < 0.5 * none.spread.0 && n.worse.1 > 0.0
}

/// The smallest N from which on every wait of the row is steady.
fn choose(ctx: &Ctx, row: &BTreeMap<u32, Pair>, keep: &dyn Fn(&Trade) -> bool) -> Option<u32> {
    let none = sums(ctx, *row.get(&0)?, keep);
    let mut chosen = None;
    for (&n, &p) in row.iter().rev().filter(|(&n, _)| n > 0) {
        if !steady(&sums(ctx, p, keep), &none) {
            break;
        }
        chosen = Some(n);
    }
    chosen
}

/// The word of the spread (PS-1492 point 1).
fn spread_word(n: &Sums, none: &Sums) -> &'static str {
    let share = |s: &Sums| s.spread.0 / s.worse.0;
    if !(n.worse.1 > 0.0 || n.worse.2 < 0.0) {
        "not seen"
    } else if n.worse.1 > 0.0 && n.spread.0 < 0.5 * none.spread.0 && share(n) < share(none) {
        "no longer hangs on the ms"
    } else if n.worse.1 > 0.0 {
        "still hangs on the ms"
    } else {
        "below zero"
    }
}

/// The word of the money of the wait: only when both ties stand on one side of zero.
fn patience_word(engine: [f64; 4], after: [f64; 4]) -> &'static str {
    if engine[2] > 0.0 && after[2] > 0.0 {
        "patience earns"
    } else if engine[3] < 0.0 && after[3] < 0.0 {
        "patience costs"
    } else {
        "-"
    }
}

type Blow = (String, String, i8, i64);

fn blow_of(l: &Lot) -> Blow {
    (
        l.trade.phase.clone(),
        l.trade.coin.clone(),
        l.trade.sd,
        l.order.t_blow,
    )
}

/// Lots whose fill differs between two cells: a blow bought in one only, or at another time or price.
fn differ(a: &[&Lot], b: &[&Lot]) -> usize {
    let of = |v: &[&Lot]| -> BTreeMap<Blow, (i64, u64, u64)> {
        v.iter()
            .map(|l| {
                let t = &l.trade;
                (blow_of(l), (t.t_in, t.p_in.to_bits(), t.p_out.to_bits()))
            })
            .collect()
    };
    let (a, b) = (of(a), of(b));
    let keys: BTreeSet<&Blow> = a.keys().chain(b.keys()).collect();
    keys.iter().filter(|&&k| a.get(k) != b.get(k)).count()
}

/// The lots of `a` whose blow `b` never bought: a grid, and their $ at the real price before the deposit.
fn only(ctx: &Ctx, a: &[&Lot], b: &[&Lot], gaps: &Charges) -> (f64, f64) {
    let held: BTreeSet<Blow> = b.iter().map(|l| blow_of(l)).collect();
    let mine: Vec<&&Lot> = a.iter().filter(|l| !held.contains(&blow_of(l))).collect();
    let usd: f64 = mine
        .iter()
        .map(|l| l.trade.size * l.real(gaps.at(l)).unwrap_or(0.0))
        .sum();
    (ctx.per_grid(mine.len()), usd / ctx.grids)
}

fn worst_chain(t: &[&Trade]) -> (f64, usize) {
    let mut by: BTreeMap<(&str, &str, i8), Vec<&Trade>> = BTreeMap::new();
    for &x in t {
        by.entry((&x.phase, &x.coin, x.sd)).or_default().push(x);
    }
    let mut worst = (0.0_f64, 0);
    for mut v in by.into_values() {
        v.sort_by_key(|t| t.t_in);
        for (i, first) in v.iter().enumerate() {
            let chain = v
                .iter()
                .skip(i)
                .take_while(|x| x.t_in - first.t_in <= CHAIN_MS);
            let (usd, n) = chain.fold((0.0, 0), |(s, n), x| (s + usd_of(x), n + 1));
            if usd < worst.0 {
                worst = (usd, n);
            }
        }
    }
    worst
}

/// $ a grid without the two coins that earned the most.
fn without_two_coins(ctx: &Ctx, t: &[&Trade]) -> f64 {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for x in t {
        *by.entry(&x.coin).or_default() += usd_of(x) / ctx.grids;
    }
    let all: f64 = by.values().sum();
    let mut v: Vec<f64> = by.into_values().collect();
    v.sort_by(|a, b| b.total_cmp(a));
    all - v.iter().take(2).sum::<f64>()
}

fn read_specs(path: &Path) -> Result<Vec<Spec>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["cell", "robot", "entry", "wait", "tie"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, robot, entry, wait, tie] = tsv::fields(&line, &at)?;
        out.push(Spec {
            id: tsv::parse(cell)?,
            group: Group {
                robot: robot.into(),
                entry: tsv::parse(entry)?,
            },
            wait: wait.into(),
            tie: tie.into(),
        });
    }
    Ok(out)
}

/// The metrics of every cell at every price: `flight`'s row, the chain, the coins, the wait from the arrival to the fill.
fn metrics(
    ctx: &Ctx,
    specs: &[Spec],
    lots: &[Lot],
    reads: &BTreeMap<(u32, &str), Read>,
) -> Vec<Line> {
    let mut out = Vec::new();
    for s in specs {
        let waited: HashMap<(&str, &str, &str, &str, &str), i64> = lots
            .iter()
            .filter(|l| l.cell == s.id)
            .map(|l| {
                let t = &l.trade;
                let key = (&*t.phase, &*t.job, &*t.coin, &*t.pos, &*t.lot);
                (key, t.t_in - l.order.t_order)
            })
            .collect();
        for view in VIEWS {
            let Some(read) = reads.get(&(s.id, view.word())) else {
                continue;
            };
            for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
                let mut line = Line::new();
                put(&mut line, "cell", s.id);
                put(&mut line, "robot", &s.group.robot);
                put(&mut line, "entry", s.group.entry);
                put(&mut line, "wait", &s.wait);
                put(&mut line, "tie", &s.tie);
                put(&mut line, "price", view.word());
                put(&mut line, "side", side);
                line.extend(row(ctx, &read.trades, None, None, sd));
                let t = taken(&read.trades, sd);
                num(&mut line, "without_two_coins", without_two_coins(ctx, &t));
                let chain = worst_chain(&t);
                num(&mut line, "chain_usd", chain.0);
                put(&mut line, "chain_lots", chain.1);
                let mut from = i64::MIN;
                for (to, name) in FILL_ENDS {
                    let of: Vec<f64> = t
                        .iter()
                        .filter(|x| {
                            let key = (&*x.phase, &*x.job, &*x.coin, &*x.pos, &*x.lot);
                            waited.get(&key).is_some_and(|&w| w > from && w <= to)
                        })
                        .map(|x| usd_of(x))
                        .collect();
                    num(&mut line, format!("{name}_n"), ctx.per_grid(of.len()));
                    num(
                        &mut line,
                        format!("{name}_usd"),
                        of.iter().sum::<f64>() / ctx.grids,
                    );
                    from = to;
                }
                out.push(line);
            }
        }
    }
    out
}

pub fn run(args: &FlightArgs) -> Result<()> {
    let cells = read_cells(&args.names)?;
    let specs = read_specs(&args.names)?;
    let spots = read_spots(&args.names)?;
    let walk: Vec<PathBuf> = args.walk.iter().cloned().collect();
    let (lots, _, grids) = lots_of(args, &args.runs, &walk, &spots, &cells)?;
    ensure!(grids > 0, "no run directory");
    let gaps = Charges::of(&lots);
    let ctx = ctx_of(args, &lots, grids);
    let of = |id: u32| -> Vec<&Lot> { lots.iter().filter(|l| l.cell == id).collect() };
    let mut reads: BTreeMap<(u32, &str), Read> = BTreeMap::new();
    for s in &specs {
        let own = of(s.id);
        for view in VIEWS {
            let trades = priced(&own, view, &gaps);
            reads.insert((s.id, view.word()), Read { trades });
        }
    }

    let groups: BTreeSet<&Group> = specs.iter().map(|s| &s.group).collect();
    let id_of = |g: &Group, wait: &str, tie: &str| {
        specs
            .iter()
            .find(|s| &s.group == g && s.wait == wait && s.tie == tie)
            .map(|s| s.id)
    };
    let waits: Vec<String> = std::iter::once("0".to_string())
        .chain(std::iter::once("whole".to_string()))
        .chain(WAITS.iter().skip(1).map(u32::to_string))
        .collect();
    let (mut table_lines, mut choice_lines, mut blow_lines) = (Vec::new(), Vec::new(), Vec::new());
    let all = |_: &Trade| true;
    for &g in &groups {
        for view in VIEWS {
            let pair = |wait: &str| -> Option<Pair> {
                Some(Pair {
                    engine: reads.get(&(id_of(g, wait, "engine")?, view.word()))?,
                    after: reads.get(&(id_of(g, wait, "after")?, view.word()))?,
                })
            };
            let row: BTreeMap<u32, Pair> = WAITS
                .iter()
                .filter_map(|&n| Some((n, pair(&n.to_string())?)))
                .collect();
            let spec_n = choose(&ctx, &row, &all);
            for wait in &waits {
                let (Some(p), Some(none)) = (pair(wait), pair("0")) else {
                    continue;
                };
                let (s, s0) = (sums(&ctx, p, &all), sums(&ctx, none, &all));
                let mut l = Line::new();
                put(&mut l, "robot", &g.robot);
                put(&mut l, "entry", g.entry);
                put(&mut l, "wait", wait);
                put(&mut l, "price", view.word());
                for (name, v) in [("engine", s.engine), ("after", s.after), ("worse", s.worse)] {
                    num(&mut l, format!("{name}_usd"), v.0);
                    num(&mut l, format!("{name}_lo"), v.1);
                    num(&mut l, format!("{name}_hi"), v.2);
                }
                put(
                    &mut l,
                    "worse_tie",
                    if s.worse_is_after { "after" } else { "engine" },
                );
                num(&mut l, "spread", s.spread.0);
                num(&mut l, "spread_lo", s.spread.1);
                num(&mut l, "spread_hi", s.spread.2);
                num(&mut l, "spread_share", s.spread.0 / s.worse.0);
                let ids = (id_of(g, wait, "engine"), id_of(g, wait, "after"));
                if let (Some(e), Some(a)) = ids {
                    num(&mut l, "fills_differ", ctx.per_grid(differ(&of(e), &of(a))));
                }
                let [e, a] = [(p.engine, none.engine), (p.after, none.after)]
                    .map(|(x, y)| less(&ctx, &kept(x, &all), &kept(y, &all)));
                for (name, d) in [("engine", e), ("after", a)] {
                    for (part, v) in ["se28", "d", "d_lo", "d_hi"].iter().zip(d) {
                        num(&mut l, format!("{name}_{part}"), v);
                    }
                }
                let late = id_of(g, wait, "late")
                    .and_then(|id| reads.get(&(id, view.word())))
                    .map(|r| sum_band(&ctx, &kept(r, &all)));
                let late = late.unwrap_or((f64::NAN, f64::NAN, f64::NAN));
                num(&mut l, "late_usd", late.0);
                num(&mut l, "late_lo", late.1);
                num(&mut l, "late_hi", late.2);
                let counted = wait != "0" && wait != "whole";
                put(
                    &mut l,
                    "spread_word",
                    if counted { spread_word(&s, &s0) } else { "-" },
                );
                put(
                    &mut l,
                    "patience_word",
                    if wait == "0" {
                        "-"
                    } else {
                        patience_word(e, a)
                    },
                );
                put(
                    &mut l,
                    "spec_n",
                    spec_n.map_or_else(|| "-".to_string(), |n| n.to_string()),
                );
                let main =
                    (g.robot.as_str(), g.entry, wait.as_str()) == MAIN && view == Price::Real;
                put(&mut l, "main", u8::from(main));
                table_lines.push(l);
            }
            if view == Price::Model || row.len() < WAITS.len() {
                continue;
            }
            // the choice price: N chosen on two months by the spec's rule (none qualifies = no wait), read on the third
            let months: BTreeSet<u32> = row
                .values()
                .flat_map(|p| kept(p.engine, &all).into_iter().map(|t| month_of(t.t_out)))
                .collect();
            let mean_all = row
                .values()
                .map(|&p| sums(&ctx, p, &all).worse.0)
                .sum::<f64>()
                / float(row.len());
            let mut total = 0.0;
            for &m in &months {
                let n = choose(&ctx, &row, &|t| month_of(t.t_out) != m).unwrap_or(0);
                let Some(&p) = row.get(&n) else {
                    continue;
                };
                let read = sums(&ctx, p, &|t| month_of(t.t_out) == m).worse.0;
                total += read;
                let mut l = Line::new();
                put(&mut l, "robot", &g.robot);
                put(&mut l, "entry", g.entry);
                put(&mut l, "price", view.word());
                put(&mut l, "month", month_name(m));
                put(&mut l, "chosen_n", n);
                num(&mut l, "worse_usd", read);
                num(&mut l, "mean_of_all_n_usd", mean_all);
                choice_lines.push(l);
            }
            let mut l = Line::new();
            put(&mut l, "robot", &g.robot);
            put(&mut l, "entry", g.entry);
            put(&mut l, "price", view.word());
            put(&mut l, "month", "sum");
            put(&mut l, "chosen_n", "-");
            num(&mut l, "worse_usd", total);
            num(&mut l, "mean_of_all_n_usd", mean_all);
            choice_lines.push(l);
        }
        for tie in ["engine", "after"] {
            let Some(zero) = id_of(g, "0", tie).map(of) else {
                continue;
            };
            for wait in waits.iter().skip(1) {
                let Some(mine) = id_of(g, wait, tie).map(of) else {
                    continue;
                };
                let mut l = Line::new();
                put(&mut l, "robot", &g.robot);
                put(&mut l, "entry", g.entry);
                put(&mut l, "wait", wait);
                put(&mut l, "tie", tie);
                let (n, usd) = only(&ctx, &zero, &mine, &gaps);
                num(&mut l, "only_without_wait_n", n);
                num(&mut l, "only_without_wait_usd", usd);
                let (n, usd) = only(&ctx, &mine, &zero, &gaps);
                num(&mut l, "only_with_wait_n", n);
                num(&mut l, "only_with_wait_usd", usd);
                blow_lines.push(l);
            }
        }
    }
    let metric_lines = metrics(&ctx, &specs, &lots, &reads);

    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    for (name, lines) in [
        ("wait-table.tsv", &table_lines),
        ("wait-choice.tsv", &choice_lines),
        ("wait-blows.tsv", &blow_lines),
        ("wait-metrics.tsv", &metric_lines),
    ] {
        let p = args.out.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))?;
    }
    println!(
        "book wait: {} cells, {} lots, {grids} grids, gap of an unknown exit {:.1} bps -> {}",
        specs.len(),
        lots.len(),
        gaps.any * 1e4,
        args.out.display()
    );
    Ok(())
}
