//! The rows, named before the first run, over every order; their tables and the attack on them.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use anyhow::Result;

use super::orders::{self, Order, DAY_MS, DEPOSIT, GRIDS};
use super::prints::{Print, Source};
use super::sim::{self, Kind, Mode, Out, Row, Take, FLIGHT};
use super::Args;

/// 1.10.2026 and 18.12.2026, days since 1970.
const FIRST_DAY: i64 = 20_727;
const LAST_DAY: i64 = 20_805;
/// 23.10.2026 19:55 - 24.10.2026 01:30 UTC.
const EVENING: (i64, i64) = (
    20_749 * DAY_MS + (19 * 60 + 55) * 60_000,
    20_750 * DAY_MS + 90 * 60_000,
);
const RESAMPLES: usize = 4_000;

/// A count of this pass as a number (every one is far under `u32::MAX`).
fn num(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

const AFTER: [i64; 3] = [2, 4, 8];
const BACK: [Option<f64>; 4] = [Some(0.003), Some(0.005), Some(0.01), None];
const TAKES: [Take; 4] = [
    Take::Pct(2.0),
    Take::Pct(2.5),
    Take::Pct(3.0),
    Take::HalfMove,
];
/// The best-founded row, named by its reason before any number was read: a 1 % (the widest of the three near-return triggers: the
/// sell is out by the time half of the 2 % bounce that sends the entry is given back) and k = half of the stick's largest 1-s move
/// (the stop is a quarter of the stick: reward to risk near 2 : 1, the owner's «желатеьно соотношение 1к1.5 или 1к2»).
pub const BEST: (Option<f64>, Take) = (Some(0.01), Take::HalfMove);

pub fn rows() -> Vec<(String, Row)> {
    let row = |kind, take| Row {
        kind,
        take,
        share: 1.0,
        stop_to_entry: false,
    };
    let mut out = vec![("live".to_string(), row(Kind::Live, Take::HalfMove))];
    for d in AFTER {
        for k in TAKES {
            out.push((
                format!("after fill {d} ms, +{}", take_name(k)),
                row(Kind::After(d), k),
            ));
        }
    }
    for a in BACK {
        for k in TAKES {
            out.push((pre_name(a, k), row(Kind::Pre(a), k)));
        }
    }
    let (a, k) = BEST;
    out.push((
        format!("{}, half the lot", pre_name(a, k)),
        Row {
            share: 0.5,
            ..row(Kind::Pre(a), k)
        },
    ));
    out.push((
        format!("{}, stop to entry after +2%", pre_name(a, k)),
        Row {
            stop_to_entry: true,
            ..row(Kind::Pre(a), k)
        },
    ));
    out
}

fn take_name(k: Take) -> String {
    match k {
        Take::Pct(k) => format!("{k}%"),
        Take::HalfMove => "half 1s move".to_string(),
    }
}

fn pre_name(a: Option<f64>, k: Take) -> String {
    let from = a.map_or("from send".to_string(), |a| {
        format!("back {:.1}%", a * 100.0)
    });
    format!("pre-sent {from}, +{}", take_name(k))
}

const BASE: Mode = Mode {
    steps: 1.0,
    ours: 1.0,
    flight: FLIGHT,
    market: false,
};

fn modes() -> Vec<(&'static str, Mode)> {
    vec![
        ("base", BASE),
        (
            "naked closed by market",
            Mode {
                market: true,
                ..BASE
            },
        ),
        ("2 steps beyond", Mode { steps: 2.0, ..BASE }),
        ("half the printed size", Mode { ours: 0.5, ..BASE }),
        ("a tenth of the printed size", Mode { ours: 0.1, ..BASE }),
        ("flight 8 ms", Mode { flight: 8, ..BASE }),
        ("flight 20 ms", Mode { flight: 20, ..BASE }),
    ]
}

/// $ of buy-back prints at 2 % our way in the first 4 ms after the fill, and how many records.
#[derive(Clone, Copy, Default)]
struct Flash {
    usd: f64,
    records: usize,
}

struct Done {
    o: usize,
    /// `[mode][row]`
    out: Vec<Vec<Out>>,
    flash: Flash,
    /// the fill print was found as the rule says
    fill_found: bool,
}

fn walk(a: &Args, orders: &[Order], rows: &[(String, Row)]) -> Result<Vec<Done>> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, o) in orders.iter().enumerate() {
        by.entry(&o.coin).or_default().push(i);
    }
    for v in by.values_mut() {
        v.sort_by_key(|&i| orders.get(i).map_or(0, |o| o.t_send));
    }
    let coins: Vec<(&str, Vec<usize>)> = by.into_iter().collect();
    let modes = modes();
    let next = AtomicUsize::new(0);
    let all = Mutex::new(Vec::with_capacity(orders.len()));
    let failed: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..a.threads.max(1) {
            scope.spawn(|| loop {
                let j = next.fetch_add(1, Ordering::Relaxed);
                let Some((coin, list)) = coins.get(j) else {
                    break;
                };
                let mut source = match Source::new(a, coin) {
                    Ok(s) => s,
                    Err(e) => {
                        if let Ok(mut f) = failed.lock() {
                            *f = Some(e);
                        }
                        break;
                    }
                };
                let mut x: Vec<Print> = Vec::new();
                let mut done = Vec::with_capacity(list.len());
                for &i in list {
                    let Some(o) = orders.get(i) else { continue };
                    source.around(o, &mut x);
                    let i_fill = if o.filled {
                        sim::fill_at(o, &x)
                    } else {
                        x.len()
                    };
                    let fill_found = !o.filled
                        || x.get(i_fill)
                            .is_some_and(|p| p.t == o.t_gone && o.sd * (p.p - o.price) < 0.0);
                    let mut flash = Flash::default();
                    if o.filled {
                        for p in x
                            .iter()
                            .skip(i_fill + 1)
                            .take_while(|p| p.t < o.t_gone + FLIGHT)
                        {
                            if p.bm == (o.sd < 0.0) && o.sd * (p.p / o.price - 1.0) >= 0.02 {
                                flash.usd += p.usd;
                                flash.records += 1;
                            }
                        }
                    }
                    let out = modes
                        .iter()
                        .map(|(_, m)| {
                            rows.iter()
                                .map(|(_, r)| sim::run(o, &x, i_fill, r, m))
                                .collect()
                        })
                        .collect();
                    done.push(Done {
                        o: i,
                        out,
                        flash,
                        fill_found,
                    });
                }
                if let Ok(mut v) = all.lock() {
                    v.append(&mut done);
                }
            });
        }
    });
    if let Ok(Some(e)) = failed.into_inner() {
        return Err(e);
    }
    let mut v = all
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread died"))?;
    v.sort_by_key(|d| orders.get(d.o).map_or((0, 0), |o| (o.grid, o.t_gone)));
    Ok(v)
}

/// One order's result in one row.
#[derive(Clone, Copy)]
struct Deal<'a> {
    o: &'a Order,
    r: Out,
    live: f64,
}

#[derive(Default)]
struct Sums {
    usd: f64,
    plus: f64,
    minus: f64,
    n: usize,
    won: usize,
    worst: f64,
    best: f64,
    big: usize,
    fall: f64,
    run: usize,
    sharpe: f64,
    months: BTreeMap<String, f64>,
    long: f64,
    short: f64,
}

/// Over the four grids: $ are the sum / 4, counts / 4, the fall the grids' mean, a row of losses the grids' worst.
fn sums(deals: &[Deal<'_>]) -> Sums {
    let mut s = Sums::default();
    let days = usize::try_from(LAST_DAY - FIRST_DAY + 1).unwrap_or(1);
    let mut daily = vec![0.0; days];
    for grid in GRIDS {
        let (mut e, mut peak, mut fall, mut run) = (0.0f64, 0.0f64, 0.0f64, 0usize);
        for d in deals.iter().filter(|d| d.o.grid == grid && d.r.position) {
            let u = d.r.pnl;
            e += u;
            peak = peak.max(e);
            fall = fall.max(peak - e);
            s.usd += u / 4.0;
            s.n += 1;
            if u > 0.0 {
                s.won += 1;
                s.plus += u / 4.0;
                run = 0;
            } else {
                s.minus += u / 4.0;
                run += 1;
                s.run = s.run.max(run);
            }
            s.worst = s.worst.min(u);
            s.best = s.best.max(u);
            if u < -7.5 {
                s.big += 1;
            }
            *s.months.entry(d.o.month.clone()).or_default() += u / 4.0;
            if d.o.sd > 0.0 {
                s.long += u / 4.0;
            } else {
                s.short += u / 4.0;
            }
            let at = usize::try_from(d.o.t_gone.div_euclid(DAY_MS) - FIRST_DAY).unwrap_or(0);
            if let Some(x) = daily.get_mut(at) {
                *x += u / 4.0;
            }
        }
        s.fall += fall / 4.0;
    }
    let n = num(daily.len());
    let mean = daily.iter().sum::<f64>() / n;
    let sd = (daily.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0)).sqrt();
    s.sharpe = if sd > 0.0 {
        mean / sd * 365f64.sqrt()
    } else {
        0.0
    };
    s
}

/// The 95 % band of the row's difference to live: the coin-days drawn again with replacement.
fn band(deals: &[Deal<'_>]) -> (f64, f64, f64) {
    let mut by: BTreeMap<(&str, i64), f64> = BTreeMap::new();
    for d in deals {
        *by.entry((&d.o.coin, d.o.t_gone.div_euclid(DAY_MS)))
            .or_default() += (d.r.pnl - d.live) / 4.0;
    }
    let v: Vec<f64> = by.values().copied().collect();
    let sum: f64 = v.iter().sum();
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut draws: Vec<f64> = (0..RESAMPLES)
        .map(|_| {
            (0..v.len())
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    v.get(
                        usize::try_from(state % u64::try_from(v.len().max(1)).unwrap_or(1))
                            .unwrap_or(0),
                    )
                    .copied()
                    .unwrap_or(0.0)
                })
                .sum()
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    let at = |per_mille: usize| {
        draws
            .get((draws.len() - 1) * per_mille / 1_000)
            .copied()
            .unwrap_or(0.0)
    };
    (sum, at(25), at(975))
}

/// The three coins the row earns most on.
fn best_coins(deals: &[Deal<'_>]) -> Vec<String> {
    let mut by: HashMap<&str, f64> = HashMap::new();
    for d in deals {
        *by.entry(&d.o.coin).or_default() += d.r.pnl;
    }
    let mut v: Vec<(&str, f64)> = by.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    v.iter().take(3).map(|x| x.0.to_string()).collect()
}

fn evening(o: &Order) -> bool {
    o.t_gone >= EVENING.0 && o.t_gone <= EVENING.1
}

fn pick<'a>(
    orders: &'a [Order],
    done: &[Done],
    mode: usize,
    row: usize,
    fine: bool,
) -> Vec<Deal<'a>> {
    done.iter()
        .filter_map(|d| {
            let o = orders.get(d.o)?;
            let r = *d.out.get(mode)?.get(row)?;
            (o.fine == fine).then_some(Deal {
                o,
                r,
                live: if o.filled && !r.dropped { o.live } else { 0.0 },
            })
        })
        .collect()
}

fn months(s: &Sums) -> String {
    s.months
        .values()
        .map(|x| format!("{x:.0}"))
        .collect::<Vec<_>>()
        .join(" / ")
}

/// The main table's two halves and the same without the evening and without the row's three best coins.
fn main_tables(
    orders: &[Order],
    done: &[Done],
    rows: &[(String, Row)],
    mode: usize,
) -> [String; 3] {
    let mut one = String::from("| row | $ | % of 500 | fall $ | fall % | Sharpe | n | won % | plus $ | minus $ | plus/minus | $ at live's fall |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let mut two = String::from("| row | worst $ | best $ | under -7.5 $ | losses in a row | Oct / Nov / Dec $ | long $ | short $ | to live $ | band 95 % | coarse step $ |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    let mut three = String::from("| row | without the evening $ | minus $ | fall $ | to live $ | without best 3 coins $ | to live $ | the 3 |\n|---|---|---|---|---|---|---|---|\n");
    let live_fall = sums(&pick(orders, done, mode, 0, true)).fall;
    for (i, (name, _)) in rows.iter().enumerate() {
        let deals = pick(orders, done, mode, i, true);
        let s = sums(&deals);
        let (diff, lo, hi) = band(&deals);
        let coarse = sums(&pick(orders, done, mode, i, false));
        let _ = writeln!(
            one,
            "| {name} | {:.0} | {:.0} | {:.0} | {:.1} | {:.1} | {:.0} | {:.0} | {:.0} | {:.0} | {:.2} | {:.0} |",
            s.usd,
            s.usd / DEPOSIT * 100.0,
            s.fall,
            s.fall / DEPOSIT * 100.0,
            s.sharpe,
            num(s.n) / 4.0,
            num(s.won) / num(s.n.max(1)) * 100.0,
            s.plus,
            s.minus,
            s.plus / -s.minus,
            s.usd * live_fall / s.fall,
        );
        let _ = writeln!(
            two,
            "| {name} | {:.1} | {:.1} | {:.1} | {} | {} | {:.0} | {:.0} | {diff:+.0} | {lo:+.0} .. {hi:+.0} | {:.0} |",
            s.worst,
            s.best,
            num(s.big) / 4.0,
            s.run,
            months(&s),
            s.long,
            s.short,
            coarse.usd,
        );
        let calm: Vec<Deal<'_>> = deals.iter().copied().filter(|d| !evening(d.o)).collect();
        let best = best_coins(&deals);
        let rest: Vec<Deal<'_>> = deals
            .iter()
            .copied()
            .filter(|d| !best.contains(&d.o.coin))
            .collect();
        let (c, r) = (sums(&calm), sums(&rest));
        let live = |v: &[Deal<'_>]| v.iter().map(|d| d.live).sum::<f64>() / 4.0;
        let _ = writeln!(
            three,
            "| {name} | {:.0} | {:.0} | {:.0} | {:+.0} | {:.0} | {:+.0} | {} |",
            c.usd,
            c.minus,
            c.fall,
            c.usd - live(&calm),
            r.usd,
            r.usd - live(&rest),
            best.join(" ").replace("USDT", ""),
        );
    }
    [one, two, three]
}

/// $ / minus $ / fall $ of every row in every mode.
fn mode_table(orders: &[Order], done: &[Done], rows: &[(String, Row)]) -> String {
    let modes = modes();
    let mut t = String::from("| row |");
    for (m, _) in &modes {
        let _ = write!(t, " {m} |");
    }
    t.push('\n');
    t.push_str("|---|");
    t.push_str(&"---|".repeat(modes.len()));
    t.push('\n');
    for (i, (name, _)) in rows.iter().enumerate() {
        let _ = write!(t, "| {name} |");
        for m in 0..modes.len() {
            let s = sums(&pick(orders, done, m, i, true));
            let _ = write!(t, " {:.0} / {:.0} / {:.0} |", s.usd, s.minus, s.fall);
        }
        t.push('\n');
    }
    t
}

/// Item 1 and 2: how often the sell stands in time, how often it is filled with no buy, and what that costs.
fn naked_tables(orders: &[Order], done: &[Done], rows: &[(String, Row)]) -> [String; 2] {
    let mut one = String::from("| trigger | lots (filled) | stands before the fill, % | never-filled orders | sell went out on them, % |\n|---|---|---|---|---|\n");
    let mut two = String::from("| row | sold with no buy yet: lots later filled | orders never filled | share of all orders, % | naked $: entry covers, stop, death | stopped | naked $: closed by market | row $ with market close |\n|---|---|---|---|---|---|---|---|\n");
    for (i, (name, row)) in rows.iter().enumerate() {
        let Kind::Pre(a) = row.kind else { continue };
        let deals = pick(orders, done, 0, i, true);
        let filled: Vec<&Deal<'_>> = deals.iter().filter(|d| d.o.filled).collect();
        let never: Vec<&Deal<'_>> = deals.iter().filter(|d| !d.o.filled).collect();
        if matches!(row.take, Take::HalfMove) && row.share >= 1.0 && !row.stop_to_entry {
            let stood = filled.iter().filter(|d| d.r.stood).count();
            let sent = never.iter().filter(|d| d.r.sent).count();
            let trigger = a.map_or_else(
                || "from send".to_string(),
                |a| format!("back {:.1}%", a * 100.0),
            );
            let _ = writeln!(
                one,
                "| {trigger} | {:.0} | {:.0} | {:.0} | {:.0} |",
                num(filled.len()) / 4.0,
                num(stood) / num(filled.len().max(1)) * 100.0,
                num(never.len()) / 4.0,
                num(sent) / num(never.len().max(1)) * 100.0,
            );
        }
        let naked = |v: &[&Deal<'_>]| num(v.iter().filter(|d| d.r.naked > 0.0).count()) / 4.0;
        let (f, n) = (naked(&filled), naked(&never));
        let pnl: f64 = deals.iter().map(|d| d.r.naked_pnl).sum::<f64>() / 4.0;
        let stopped = num(deals.iter().filter(|d| d.r.naked_stopped).count()) / 4.0;
        let market = pick(orders, done, 1, i, true);
        let _ = writeln!(
            two,
            "| {name} | {f:.1} | {n:.1} | {:.1} | {pnl:+.1} | {stopped:.1} | {:+.1} | {:.0} |",
            (f + n) * 4.0 / num(deals.len().max(1)) * 100.0,
            market.iter().map(|d| d.r.naked_pnl).sum::<f64>() / 4.0,
            sums(&market).usd,
        );
    }
    [one, two]
}

fn quantile(v: &mut [f64], percent: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len().saturating_sub(1) * percent / 100)
        .copied()
        .unwrap_or(0.0)
}

/// The attack's parts (c), (e) and (f) for the chosen rows.
fn attack(orders: &[Order], done: &[Done], rows: &[(String, Row)]) -> String {
    let mut t = String::new();
    // (c) who trades 2 % our way in the first 4 ms
    let lots: Vec<&Done> = done
        .iter()
        .filter(|d| orders.get(d.o).is_some_and(|o| o.fine && o.filled))
        .collect();
    let mut usd: Vec<f64> = lots
        .iter()
        .filter(|d| d.flash.records > 0)
        .map(|d| d.flash.usd)
        .collect();
    let records: usize = lots.iter().map(|d| d.flash.records).sum();
    let with = usd.len();
    let total: f64 = usd.iter().sum();
    let _ = writeln!(
        t,
        "(c) lots with a taker's print 2 % our way under 4 ms after the fill: {:.0} of {:.0} ({:.0} %); $ per such lot p10 / p25 / median / p75 / p90: {:.0} / {:.0} / {:.0} / {:.0} / {:.0}; records {:.0}; $ in all (a grid) {:.0}\n",
        num(with) / 4.0,
        num(lots.len()) / 4.0,
        num(with) / num(lots.len().max(1)) * 100.0,
        quantile(&mut usd, 10),
        quantile(&mut usd, 25),
        quantile(&mut usd, 50),
        quantile(&mut usd, 75),
        quantile(&mut usd, 90),
        num(records) / 4.0,
        total / 4.0,
    );
    t.push_str("| row | gain to live $ | IRYS | POWER | ten best days | without IRYS and POWER | without the ten days | on live's losers and orders never filled $ | winners cut short $ | winners improved $ | live winners' plus $ |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for (i, (name, _)) in rows.iter().enumerate().skip(1) {
        let deals = pick(orders, done, 0, i, true);
        let gain: f64 = deals.iter().map(|d| d.r.pnl - d.live).sum::<f64>() / 4.0;
        let coin = |c: &str| {
            deals
                .iter()
                .filter(|d| d.o.coin == c)
                .map(|d| d.r.pnl - d.live)
                .sum::<f64>()
                / 4.0
        };
        let mut by: BTreeMap<i64, f64> = BTreeMap::new();
        for d in &deals {
            *by.entry(d.o.t_gone.div_euclid(DAY_MS)).or_default() += (d.r.pnl - d.live) / 4.0;
        }
        let mut days: Vec<f64> = by.values().copied().collect();
        days.sort_by(|a, b| b.total_cmp(a));
        let ten: f64 = days.iter().take(10).sum();
        let part = |keep: &dyn Fn(&Deal<'_>) -> bool| {
            deals
                .iter()
                .filter(|d| keep(d))
                .map(|d| d.r.pnl - d.live)
                .sum::<f64>()
                / 4.0
        };
        let irys = coin("IRYSUSDT");
        let power = coin("POWERUSDT");
        let _ = writeln!(
            t,
            "| {name} | {gain:+.0} | {irys:+.0} | {power:+.0} | {ten:+.0} | {:+.0} | {:+.0} | {:+.0} | {:+.0} | {:+.0} | {:.0} |",
            gain - irys - power,
            gain - ten,
            part(&|d| d.live <= 0.0),
            part(&|d| d.live > 0.0 && d.r.pnl < d.live),
            part(&|d| d.live > 0.0 && d.r.pnl > d.live),
            deals.iter().filter(|d| d.live > 0.0).map(|d| d.live).sum::<f64>() / 4.0,
        );
    }
    t
}

pub fn run(a: &Args) -> Result<String> {
    let start = std::time::Instant::now();
    let orders = orders::read(&a.out.join("orders.tsv"))?;
    // the raw-trade windows are cut for the fine-step orders alone
    let orders: Vec<Order> = orders
        .into_iter()
        .filter(|o| a.raw.is_none() || o.fine)
        .collect();
    let rows = rows();
    let done = walk(a, &orders, &rows)?;
    let tag = if a.raw.is_some() { "raw" } else { "store" };
    let missed = done.iter().filter(|d| !d.fill_found).count();
    let fine_missed = done
        .iter()
        .filter(|d| !d.fill_found && orders.get(d.o).is_some_and(|o| o.fine))
        .count();
    let no_print = done
        .iter()
        .flat_map(|d| d.out.first().into_iter().flatten())
        .filter(|r| r.no_print)
        .count();
    let dropped = |mode: usize| {
        done.iter()
            .filter(|d| orders.get(d.o).is_some_and(|o| o.fine))
            .filter(|d| {
                d.out
                    .get(mode)
                    .and_then(|v| v.first())
                    .is_some_and(|r| r.dropped)
            })
            .count()
    };
    let head = format!(
        "prints: {tag}; orders {}; fill print not found on {missed} ({fine_missed} fine); closes with no print in the window {no_print}; lots whose fill print is before the arrival and that do not fill later (all grids): 8 ms {}, 20 ms {}; rows {}; wall {:.0} s\n",
        orders.len(),
        dropped(5),
        dropped(6),
        rows.len(),
        start.elapsed().as_secs_f64(),
    );
    let write =
        |name: &str, text: &str| std::fs::write(a.out.join(format!("{tag}-{name}.md")), text);
    let [one, two, three] = main_tables(&orders, &done, &rows, 0);
    write("rows", &one)?;
    write("rows-parts", &two)?;
    write("rows-without", &three)?;
    write("modes", &mode_table(&orders, &done, &rows))?;
    let [stands, naked] = naked_tables(&orders, &done, &rows);
    write("stands", &stands)?;
    write("naked", &naked)?;
    write("attack", &attack(&orders, &done, &rows))?;
    let mut per = String::from("row\tgrid\tcoin\tsd\tt_gone\tfilled\tlive\tpnl\tnaked\tstood\n");
    for (i, (name, _)) in rows.iter().enumerate() {
        for d in pick(&orders, &done, 0, i, true) {
            let _ = writeln!(
                per,
                "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                d.o.grid,
                d.o.coin,
                d.o.sd,
                d.o.t_gone,
                u8::from(d.o.filled),
                d.live,
                d.r.pnl,
                d.r.naked,
                u8::from(d.r.stood)
            );
        }
    }
    std::fs::write(a.out.join(format!("{tag}-per-order.tsv")), per)?;
    std::fs::write(a.out.join(format!("{tag}-head.txt")), &head)?;
    Ok(head)
}
