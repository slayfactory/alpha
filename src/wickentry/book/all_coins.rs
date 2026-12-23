//! TK-1125, PS-1504 with PS-1505 ... 1507: the robot on every contract beside the list's own run, at the model and the three real
//! prices. Tables only, one 500 $ deposit a grid; `own` = a deposit of the group alone, `part` = the group's share of the all-contracts
//! book. Owner: «как будто можно болше поискать в каждом месяце» · «проверь еще с ебаным шагом цены монеты» · «ты тестил другие рычаги
//! тут? ОТ натр или топ другой или топ объёма + топ натр».

use std::collections::HashSet;

use super::*;
use crate::wickentry::book::read::ORIGIN_MS;
use crate::wickentry::book::{Answer, BANDS_PCT};
use crate::wickfit::DAY0;
use crate::wickwin::watch::series_span;

/// The prices of a table: the model, then the three real ones the word is read from.
const AT: [(Price, &str); 4] = [
    (Price::Model, "model"),
    (Price::Real, "last"),
    (Price::Own, "own"),
    (Price::After, "after"),
];
const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];
const MONTHS: [(&str, u32); 3] = [("oct", 202_610), ("nov", 202_611), ("dec", 202_612)];
/// PS-1507: the volume of the day before, $, the owner's borders
const VOL_IN: (f64, f64) = (70e6, 850e6);
/// PS-1504 row 4: the price step over the price
const STEP_CUT: f64 = 0.0005;
/// the 0.5 % band of the stored book
const NEAR: usize = 4;

pub struct AllArgs {
    /// `coin sym day usd step_e8`
    pub days: PathBuf,
    /// the directory with `rank.i16` (hours x coins from `DAY0`) and `rank-syms.txt`
    pub rank: PathBuf,
    /// the known wicks, `sym tk`
    pub events: PathBuf,
    /// the minute store the NATR values are made from
    pub m42: PathBuf,
    /// the cell of every contract and the list's cell
    pub cell: u32,
    pub list: u32,
    /// the step files `sym day step`; with them `all_deposit.rs`: the deposit of resting orders beside today's, the choice by step
    pub resting: Vec<PathBuf>,
}

/// What is known of one lot beside its trade.
#[derive(Clone, Copy, Debug, Default)]
struct Attr {
    ours: bool,
    blow24: bool,
    quiet30: bool,
    vol: Option<f64>,
    vol_rank: Option<usize>,
    step: Option<f64>,
    /// hour rank by NATR, 0 = none
    rank: i16,
    natr: Option<f64>,
    /// 1 ... 5 by the NATR value, 0 = none
    fifth: usize,
    /// $ beyond our price over the lot: the ms of the fill, the next 100 ms
    ratio: [f64; 2],
    /// lot over the $ of the exit's side of the book: within 10 %, within 0.5 %
    depth: Option<(f64, f64)>,
}

type AttrKey = (u32, String, String, i64);
type Attrs = HashMap<AttrKey, Attr>;
type Pick = (&'static str, fn(&Attr) -> bool);
/// (coin, exit, side) -> ($ within the last band, $ within 0.5 %) of the exit's side of the book.
type Depths = HashMap<(String, i64, i8), (f64, f64)>;

fn key_of(cell: u32, t: &Trade) -> AttrKey {
    (cell, t.phase.clone(), t.coin.clone(), t.t_in)
}

const GROUPS: [Pick; 28] = [
    ("all", |_| true),
    ("natr_top10", |a| (1..=10).contains(&a.rank)),
    ("natr_top25", |a| (1..=25).contains(&a.rank)),
    ("natr_top50", |a| (1..=50).contains(&a.rank)),
    ("natr_top100", |a| (1..=100).contains(&a.rank)),
    ("natr_past100", |a| a.rank > 100),
    ("natr_no_rank", |a| a.rank == 0),
    ("vol_under5", |a| a.vol.is_some_and(|v| v < 5e6)),
    ("vol_5_20", |a| {
        a.vol.is_some_and(|v| (5e6..20e6).contains(&v))
    }),
    ("vol_20_70", |a| {
        a.vol.is_some_and(|v| (20e6..70e6).contains(&v))
    }),
    ("vol_70_850", |a| volume_in(a)),
    ("vol_over850", |a| a.vol.is_some_and(|v| v >= VOL_IN.1)),
    ("vol_unknown", |a| a.vol.is_none()),
    ("vol_top100", |a| a.vol_rank.is_some_and(|r| r <= 100)),
    ("natr25_and_vol100", |a| {
        (1..=25).contains(&a.rank) && a.vol_rank.is_some_and(|r| r <= 100)
    }),
    ("natr50_and_vol100", |a| {
        (1..=50).contains(&a.rank) && a.vol_rank.is_some_and(|r| r <= 100)
    }),
    ("natr_fifth1", |a| a.fifth == 1),
    ("natr_fifth2", |a| a.fifth == 2),
    ("natr_fifth3", |a| a.fifth == 3),
    ("natr_fifth4", |a| a.fifth == 4),
    ("natr_fifth5", |a| a.fifth == 5),
    ("step_under005", |a| a.step.is_some_and(|s| s < STEP_CUT)),
    ("step_005_up", |a| a.step.is_some_and(|s| s >= STEP_CUT)),
    ("ours", |a| a.ours),
    ("blow24_not_ours", |a| !a.ours && a.blow24),
    ("quiet30_not_ours", |a| !a.ours && a.quiet30),
    ("rest_not_ours", |a| !a.ours && !a.blow24 && !a.quiet30),
    ("outside_list", |a| !a.ours),
];

fn volume_in(a: &Attr) -> bool {
    a.vol.is_some_and(|v| v >= VOL_IN.0 && v < VOL_IN.1)
}

/// `days.tsv`: (coin, day) -> ($ of the day, its place among the coins of the day, price step).
type Days = HashMap<(String, i64), (f64, usize, f64)>;

fn read_days(path: &Path) -> Result<Days> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "day", "usd", "step_e8"])?;
    let mut by: BTreeMap<i64, Vec<(f64, String, f64)>> = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [sym, day, usd, step] = tsv::fields(&line, &at)?;
        by.entry(tsv::parse(day)?).or_default().push((
            tsv::parse(usd)?,
            sym.to_string(),
            tsv::parse::<f64>(step)? / 1e8,
        ));
    }
    let mut out = HashMap::new();
    for (day, mut coins) in by {
        coins.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        for (i, (usd, sym, step)) in coins.into_iter().enumerate() {
            out.insert((sym, day), (usd, i + 1, step));
        }
    }
    Ok(out)
}

/// The known wicks of a coin, sorted.
fn read_wicks(path: &Path) -> Result<HashMap<String, Vec<i64>>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["sym", "tk"])?;
    let mut out: HashMap<String, Vec<i64>> = HashMap::new();
    for line in lines {
        let line = line?;
        let [sym, tk] = tsv::fields(&line, &at)?;
        out.entry(sym.to_string())
            .or_default()
            .push(tsv::parse(tk)?);
    }
    for v in out.values_mut() {
        v.sort_unstable();
    }
    Ok(out)
}

/// (a wick known in the 24 h before `t`, none in the 30 days before it or ever)
fn wick_flags(wicks: Option<&Vec<i64>>, t: i64) -> (bool, bool) {
    let last = wicks.and_then(|w| {
        w.partition_point(|&x| x <= t)
            .checked_sub(1)
            .and_then(|i| w.get(i))
            .copied()
    });
    (
        last.is_some_and(|x| x >= t - DAY_MS),
        last.is_none_or(|x| x < t - 30 * DAY_MS),
    )
}

/// $ strictly beyond our price in [fill, fill] and [fill, fill + 100 ms], over the lot.
fn read_beyond(root: &Path, coin: &str, lots: &[&Lot]) -> Vec<[f64; 2]> {
    let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
    lots.iter()
        .map(|l| {
            let from = l.trade.t_in;
            let (slice, usd) = tape.slice_usd(from, from + 101, from);
            if !slice.ok || l.trade.size <= 0.0 {
                return [f64::NAN; 2];
            }
            let (price, sd) = (l.trade.p_in, f64::from(l.trade.sd));
            let tol = price.abs() * 1e-9;
            let mut out = [0.0; 2];
            for ((&t, &pe8), &v) in slice.t.iter().zip(&slice.pe8).zip(&usd) {
                if t < from || t > from + 100 || sd * (price - f64_from_i64(pe8) / 1e8) <= tol {
                    continue;
                }
                let [now, soon] = &mut out;
                *soon += v / l.trade.size;
                if t == from {
                    *now += v / l.trade.size;
                }
            }
            out
        })
        .collect()
}

/// The attributes of every lot of the two cells.
fn attributes(args: &FlightArgs, a: &AllArgs, lots: &[Lot]) -> Result<Attrs> {
    let days = read_days(&a.days)?;
    let wicks = read_wicks(&a.events)?;
    let syms = std::fs::read_to_string(a.rank.join("rank-syms.txt"))
        .with_context(|| format!("read {}/rank-syms.txt", a.rank.display()))?;
    let syms: HashMap<&str, usize> = syms.split_whitespace().zip(0usize..).collect();
    let bytes = std::fs::read(a.rank.join("rank.i16"))
        .with_context(|| format!("read {}/rank.i16", a.rank.display()))?;
    let ranks: Vec<i16> = bytes
        .chunks_exact(2)
        .filter_map(|c| <[u8; 2]>::try_from(c).ok().map(i16::from_le_bytes))
        .collect();
    let list: HashSet<(&str, &str, i64)> = lots
        .iter()
        .filter(|l| l.cell == a.list)
        .map(|l| (l.trade.phase.as_str(), l.trade.coin.as_str(), l.trade.t_in))
        .collect();
    let of: Vec<&Lot> = lots
        .iter()
        .filter(|l| l.cell == a.cell || l.cell == a.list)
        .collect();
    let mut by_coin: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
    for l in &of {
        by_coin.entry(l.trade.coin.as_str()).or_default().push(l);
    }
    let names: Vec<String> = by_coin.keys().map(|c| (*c).to_string()).collect();
    let natr: HashMap<String, Vec<f32>> = series_span(&a.m42, &names, args.threads, LAST_DAY)?
        .into_iter()
        .map(|s| (s.sym, s.natr))
        .collect();
    let coins: Vec<(&str, Vec<&Lot>)> = by_coin
        .into_iter()
        .map(|(c, mut v)| {
            v.sort_by_key(|l| l.trade.t_in);
            (c, v)
        })
        .collect();
    let beyond = par_map(&coins, args.threads, |c| read_beyond(&args.tape, c.0, &c.1));
    let depth = read_depth(args, &of)?;
    let mut out = HashMap::new();
    for ((coin, list_of), ratios) in coins.iter().zip(beyond) {
        for (l, ratio) in list_of.iter().zip(ratios) {
            let t = l.order.t_blow;
            let day = t.div_euclid(DAY_MS);
            let before = days.get(&((*coin).to_string(), day - 1));
            let step = days
                .get(&((*coin).to_string(), day))
                .or(before)
                .map(|d| d.2 / l.trade.p_in);
            let hour = usize::try_from((t - DAY0 * DAY_MS).div_euclid(HOUR_MS)).ok();
            let rank = hour
                .zip(syms.get(*coin))
                .and_then(|(h, &k)| ranks.get(h * syms.len() + k))
                .copied()
                .unwrap_or(0);
            let value = hour
                .and_then(|h| natr.get(*coin).and_then(|v| v.get(h)))
                .map(|&v| f64::from(v))
                .filter(|v| v.is_finite());
            let (blow24, quiet30) = wick_flags(wicks.get(*coin), t);
            out.insert(
                key_of(l.cell, &l.trade),
                Attr {
                    ours: list.contains(&(l.trade.phase.as_str(), *coin, l.trade.t_in)),
                    blow24,
                    quiet30,
                    vol: before.map(|d| d.0),
                    vol_rank: before.map(|d| d.1),
                    step,
                    rank,
                    natr: value,
                    fifth: 0,
                    ratio,
                    depth: depth
                        .get(&((*coin).to_string(), l.trade.t_out, l.trade.sd))
                        .map(|&(all, near)| (l.trade.size / all, l.trade.size / near)),
                },
            );
        }
    }
    fifths(&mut out, a.cell);
    Ok(out)
}

/// The five equal groups of the NATR value, cut on the lots of the all-contracts cell.
fn fifths(attrs: &mut Attrs, cell: u32) {
    let mut values: Vec<f64> = attrs
        .iter()
        .filter(|(k, _)| k.0 == cell)
        .filter_map(|(_, a)| a.natr)
        .collect();
    values.sort_by(f64::total_cmp);
    let borders: Vec<f64> = (1..5)
        .filter_map(|i| values.get(i * values.len() / 5).copied())
        .collect();
    for a in attrs.values_mut() {
        a.fifth = a
            .natr
            .map_or(0, |v| 1 + borders.iter().filter(|&&b| v >= b).count());
    }
    let shown: Vec<String> = borders.iter().map(|b| format!("{b:.4}")).collect();
    println!("all: borders of the NATR fifths {}", shown.join(" "));
}

/// The $ of the exit's side of the stored book at the exit: within the last and the 0.5 % band of `BANDS_PCT`.
fn read_depth(args: &FlightArgs, lots: &[&Lot]) -> Result<Depths> {
    let jobs = pipeline::jobs(lots.iter().map(|l| {
        (
            l.trade.coin.clone(),
            l.trade.t_out.div_euclid(HOUR_MS),
            l.trade.t_out,
        )
    }));
    let pass = pipeline::pass(&jobs, &args.books)?;
    pass.check()?;
    let mut books: HashMap<(&str, i64), Answer> = HashMap::new();
    for (job, hour) in jobs.iter().zip(&pass.hours) {
        for a in &hour.answers {
            books.insert((job.coin.as_str(), a.t), *a);
        }
    }
    Ok(lots
        .iter()
        .filter_map(|l| {
            let book = books.get(&(l.trade.coin.as_str(), l.trade.t_out))?.book?;
            let side = if l.trade.sd > 0 { book.b } else { book.a };
            let all = side.get(BANDS_PCT.len() - 1).copied()?;
            let near = side.get(NEAR).copied()?;
            Some((
                (l.trade.coin.clone(), l.trade.t_out, l.trade.sd),
                (all, near),
            ))
        })
        .collect())
}

/// The all-contracts run and the list's run with what every table is read with.
struct Read<'a> {
    a: &'a AllArgs,
    ctx: &'a Ctx,
    gaps: &'a Charges,
    attrs: Attrs,
    all: Vec<&'a Lot>,
    list: Vec<&'a Lot>,
}

impl<'a> Read<'a> {
    fn attr(&self, cell: u32, t: &Trade) -> Attr {
        self.attrs
            .get(&key_of(cell, t))
            .copied()
            .unwrap_or_default()
    }

    fn some(&self, lots: &[&'a Lot], keep: impl Fn(&Attr) -> bool) -> Vec<&'a Lot> {
        lots.iter()
            .copied()
            .filter(|l| keep(&self.attr(l.cell, &l.trade)))
            .collect()
    }

    fn band(&self, t: &[&Trade]) -> (f64, f64, f64, f64) {
        let b = blocks_of(self.ctx, t);
        let (lo, hi, se) = self.ctx.band(&b);
        (b.iter().sum(), lo, hi, se)
    }

    /// (difference, low, high, standard error) of two books over the same 3-day blocks.
    fn diff(&self, a: &[&Trade], b: &[&Trade]) -> (f64, f64, f64, f64) {
        let d: Vec<f64> = blocks_of(self.ctx, a)
            .iter()
            .zip(&blocks_of(self.ctx, b))
            .map(|(a, b)| a - b)
            .collect();
        let (lo, hi, se) = self.ctx.band(&d);
        (d.iter().sum(), lo, hi, se)
    }
}

/// The trades of one month (GMT+4, by the exit).
fn of_month<'t>(t: &[&'t Trade], month: u32) -> Vec<&'t Trade> {
    t.iter()
        .copied()
        .filter(|x| month_of(x.t_out) == month)
        .collect()
}

/// The band of one month: only the 3-day blocks that hold a trade time of the month are drawn.
fn month_band(ctx: &Ctx, t: &[&Trade], base: &[&Trade], month: u32) -> (f64, f64, f64) {
    let d: Vec<f64> = blocks_of(ctx, &of_month(t, month))
        .iter()
        .zip(&blocks_of(ctx, &of_month(base, month)))
        .enumerate()
        .filter(|(i, _)| {
            let start = ORIGIN_MS + (ctx.first + i64::try_from(*i).unwrap_or(0)) * 3 * DAY_MS;
            (0..3).any(|k| month_of(start + k * DAY_MS) == month)
        })
        .map(|(_, (a, b))| a - b)
        .collect();
    let (lo, hi, _) = ctx.band(&d);
    (d.iter().sum(), lo, hi)
}

fn coin_sums(t: &[&Trade], grids: f64) -> BTreeMap<String, f64> {
    let mut by: BTreeMap<String, f64> = BTreeMap::new();
    for x in t {
        *by.entry(x.coin.clone()).or_default() += usd_of(x) / grids;
    }
    by
}

/// The coin that adds most to `a` less `b`.
fn top_coin(a: &[&Trade], b: &[&Trade], grids: f64) -> String {
    let mut by = coin_sums(a, grids);
    for (coin, usd) in coin_sums(b, grids) {
        *by.entry(coin).or_default() -= usd;
    }
    by.into_iter()
        .max_by(|x, y| x.1.total_cmp(&y.1))
        .map_or_else(|| "-".to_string(), |x| x.0)
}

fn without<'t>(t: &[&'t Trade], coin: &str) -> Vec<&'t Trade> {
    t.iter().copied().filter(|x| x.coin != coin).collect()
}

/// The columns of one book: $, band, % of the deposit, trades, won, $ a trade, drawdown, without the top coin, months.
fn money_columns(r: &Read<'_>, line: &mut Line, t: &[&Trade]) {
    let (usd, lo, hi, se) = r.band(t);
    num(line, "usd", usd);
    num(line, "lo", lo);
    num(line, "hi", hi);
    num(line, "se28", 2.8 * se);
    num(line, "pct_of_500", usd / DEPOSIT * 100.0);
    num(line, "trades", r.ctx.per_grid(t.len()));
    let won = t.iter().filter(|x| usd_of(x) > 0.0).count();
    num(line, "won", float(won) / float(t.len()));
    num(line, "usd_trade", usd / r.ctx.per_grid(t.len()));
    let mut grids: BTreeMap<&str, Vec<(i64, f64)>> = BTreeMap::new();
    for x in t {
        grids
            .entry(x.phase.as_str())
            .or_default()
            .push((x.t_out, usd_of(x)));
    }
    let dd: Vec<f64> = grids.values_mut().map(|v| drawdown_of(v).0).collect();
    num(line, "dd", mean(&dd));
    let top = top_coin(t, &[], r.ctx.grids);
    num(line, "without_top_coin", r.band(&without(t, &top)).0);
    put(line, "top_coin", top);
    for (name, month) in MONTHS {
        let m = of_month(t, month);
        num(
            line,
            name,
            m.iter().map(|x| usd_of(x)).sum::<f64>() / r.ctx.grids,
        );
    }
}

/// PS-1504 MAIN: all contracts less the list, each on its own deposit.
fn main_table(r: &Read<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut lows: Vec<(usize, f64, bool)> = Vec::new();
    for (price, name) in AT {
        let all = priced(&r.all, price, r.gaps);
        let list = priced(&r.list, price, r.gaps);
        for (side, sd) in SIDES {
            let (a, b) = (taken(&all, sd), taken(&list, sd));
            let (diff, lo, hi, se) = r.diff(&a, &b);
            let coin = top_coin(&a, &b, r.ctx.grids);
            let (rest, rlo, rhi, _) = r.diff(&without(&a, &coin), &without(&b, &coin));
            let mut l = Line::new();
            put(&mut l, "price", name);
            put(&mut l, "side", side);
            let (all_usd, all_lo, all_hi, _) = r.band(&a);
            let (list_usd, list_lo, list_hi, _) = r.band(&b);
            for (column, v) in [
                ("all_usd", all_usd),
                ("all_lo", all_lo),
                ("all_hi", all_hi),
                ("list_usd", list_usd),
                ("list_lo", list_lo),
                ("list_hi", list_hi),
                ("diff", diff),
                ("diff_lo", lo),
                ("diff_hi", hi),
                ("se28", 2.8 * se),
                ("diff_without_coin", rest),
                ("without_lo", rlo),
                ("without_hi", rhi),
            ] {
                num(&mut l, column, v);
            }
            put(&mut l, "coin", coin);
            for (month, m) in MONTHS {
                let (d, mlo, mhi) = month_band(r.ctx, &a, &b, m);
                num(&mut l, format!("{month}_diff"), d);
                num(&mut l, format!("{month}_lo"), mlo);
                num(&mut l, format!("{month}_hi"), mhi);
            }
            if sd == 0 && price != Price::Model {
                lows.push((lines.len(), lo, lo > 0.0 && rest > 0.0));
            }
            put(&mut l, "word", "-");
            lines.push(l);
        }
    }
    read_word(&mut lines, &lows, "all contracts are better");
    lines
}

/// The word goes to the real price with the lowest lower edge.
fn read_word(lines: &mut [Line], lows: &[(usize, f64, bool)], yes: &str) {
    if let Some(&(i, _, holds)) = lows.iter().min_by(|a, b| a.1.total_cmp(&b.1)) {
        if let Some(cell) = lines.get_mut(i).and_then(|l| l.last_mut()) {
            cell.1 = if holds { yes } else { "not told apart" }.to_string();
        }
    }
}

/// (difference of $ a trade inside and outside, low, high): 3-day blocks drawn with replacement.
fn per_trade_diff(ctx: &Ctx, inside: &[&Trade], outside: &[&Trade]) -> (f64, f64, f64) {
    let ones = |t: &[&Trade]| {
        let n = ctx.by_block(t.iter().map(|t| (t.t_in, 1.0)));
        (blocks_of(ctx, t), n)
    };
    let ((ua, na), (ub, nb)) = (ones(inside), ones(outside));
    let diff = |pick: &mut dyn Iterator<Item = usize>| {
        let mut s = [0.0; 4];
        for i in pick {
            for (s, v) in s.iter_mut().zip([&ua, &na, &ub, &nb]) {
                *s += v.get(i).copied().unwrap_or(0.0);
            }
        }
        let [ua, na, ub, nb] = s;
        ua / na - ub / nb
    };
    let at = diff(&mut (0..ua.len()));
    let mut state = ctx.seed;
    let k = u64::try_from(ua.len()).unwrap_or(1).max(1);
    let mut draws: Vec<f64> = (0..ctx.draws)
        .map(|_| {
            diff(&mut (0..ua.len()).map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                usize::try_from((state >> 33) % k).unwrap_or(0)
            }))
        })
        .filter(|d| d.is_finite())
        .collect();
    draws.sort_by(f64::total_cmp);
    let q = |share: usize| {
        draws
            .get(draws.len().saturating_sub(1) * share / 1000)
            .copied()
            .unwrap_or(f64::NAN)
    };
    (at, q(25), q(975))
}

/// PS-1507: $ a trade of the 70 - 850 M$ coins against the rest, inside the all-contracts book; the book of those coins alone.
fn volume_table(r: &Read<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut lows: Vec<(usize, f64, bool)> = Vec::new();
    let cell = r.a.cell;
    for (price, name) in AT {
        let all = priced(&r.all, price, r.gaps);
        let own = priced(&r.some(&r.all, volume_in), price, r.gaps);
        for (side, sd) in SIDES {
            let a = taken(&all, sd);
            let (inside, outside): (Vec<&Trade>, Vec<&Trade>) =
                a.iter().copied().partition(|t| volume_in(&r.attr(cell, t)));
            let (diff, lo, hi) = per_trade_diff(r.ctx, &inside, &outside);
            let coin = top_coin(&inside, &[], r.ctx.grids);
            let (rest, rlo, rhi) =
                per_trade_diff(r.ctx, &without(&inside, &coin), &without(&outside, &coin));
            let a_trade = |t: &[&Trade]| mean(&t.iter().map(|x| usd_of(x)).collect::<Vec<_>>());
            let mut l = Line::new();
            put(&mut l, "price", name);
            put(&mut l, "side", side);
            for (column, v) in [
                ("trades_in", r.ctx.per_grid(inside.len())),
                ("usd_trade_in", a_trade(&inside)),
                ("trades_rest", r.ctx.per_grid(outside.len())),
                ("usd_trade_rest", a_trade(&outside)),
                ("diff", diff),
                ("diff_lo", lo),
                ("diff_hi", hi),
                ("diff_without_coin", rest),
                ("without_lo", rlo),
                ("without_hi", rhi),
            ] {
                num(&mut l, column, v);
            }
            put(&mut l, "coin", coin);
            money_columns(r, &mut l, &taken(&own, sd));
            if sd == 0 && price != Price::Model {
                lows.push((lines.len(), lo, lo > 0.0 && rlo > 0.0));
            }
            put(&mut l, "word", "-");
            lines.push(l);
        }
    }
    read_word(&mut lines, &lows, "volume helps");
    lines
}

/// Every group on its own deposit and as its part of the all-contracts book.
fn rows_table(r: &Read<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    for (price, name) in AT {
        let all = priced(&r.all, price, r.gaps);
        for (group, keep) in GROUPS {
            let own = priced(&r.some(&r.all, keep), price, r.gaps);
            for (side, sd) in SIDES {
                let part: Vec<&Trade> = taken(&all, sd)
                    .into_iter()
                    .filter(|t| keep(&r.attr(r.a.cell, t)))
                    .collect();
                for (book, t) in [("own", taken(&own, sd)), ("part", part)] {
                    let mut l = Line::new();
                    put(&mut l, "price", name);
                    put(&mut l, "group", group);
                    put(&mut l, "book", book);
                    put(&mut l, "side", side);
                    money_columns(r, &mut l, &t);
                    lines.push(l);
                }
            }
        }
    }
    lines
}

/// PS-1504 row 1 and PS-1506 row 9: each lot cut to the $ that traded beyond our price.
fn fill_table(r: &Read<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    let cell = r.a.cell;
    for (price, name) in AT {
        let all = priced(&r.all, price, r.gaps);
        for (side, sd) in SIDES {
            let t = taken(&all, sd);
            for (window, i) in [("ms_of_fill", 0usize), ("next_100ms", 1)] {
                let known: Vec<(f64, f64)> = t
                    .iter()
                    .filter_map(|x| {
                        let v = r.attr(cell, x).ratio.get(i).copied()?;
                        v.is_finite().then_some((v, usd_of(x)))
                    })
                    .collect();
                let grids = r.ctx.grids;
                let sum = |keep: &dyn Fn(f64) -> bool| -> (f64, f64) {
                    let of: Vec<f64> = known.iter().filter(|x| keep(x.0)).map(|x| x.1).collect();
                    (float(of.len()) / grids, of.iter().sum::<f64>() / grids)
                };
                let (n, usd) = sum(&|_| true);
                let (n1, usd1) = sum(&|v| v < 1.0);
                let (n2, usd2) = sum(&|v| v < 2.0);
                let cut = |over: f64| {
                    known
                        .iter()
                        .map(|&(v, u)| u * (v / over).min(1.0))
                        .sum::<f64>()
                        / grids
                };
                let mut l = Line::new();
                put(&mut l, "price", name);
                put(&mut l, "side", side);
                put(&mut l, "window", window);
                for (column, v) in [
                    ("trades", n),
                    ("unknown", r.ctx.per_grid(t.len()) - n),
                    ("usd", usd),
                    ("usd_cut_to_all", cut(1.0)),
                    ("usd_cut_to_quarter", cut(4.0)),
                    ("share_under1", n1 / n),
                    ("usd_under1", usd1),
                    ("share_under2", n2 / n),
                    ("usd_trade_under2", usd2 / n2),
                    ("usd_trade_2_up", (usd - usd2) / (n - n2)),
                ] {
                    num(&mut l, column, v);
                }
                lines.push(l);
            }
        }
    }
    lines
}

/// PS-1504 row 2 (the exit against the standing book) and row 6 (the signals the 500 $ limit refuses).
fn depth_table(r: &Read<'_>) -> Vec<Line> {
    let cell = r.a.cell;
    let all = priced(&r.all, Price::Own, r.gaps);
    SIDES
        .iter()
        .map(|&(side, sd)| {
            let t = taken(&all, sd);
            let known: Vec<(f64, f64, f64)> = t
                .iter()
                .filter_map(|x| r.attr(cell, x).depth.map(|d| (d.0, d.1, usd_of(x))))
                .collect();
            let mut near: Vec<f64> = known.iter().map(|k| k.1).collect();
            near.sort_by(f64::total_cmp);
            let thin: Vec<f64> = known.iter().filter(|k| k.1 > 0.5).map(|k| k.2).collect();
            let mut l = Line::new();
            put(&mut l, "side", side);
            for (column, v) in [
                ("trades", r.ctx.per_grid(t.len())),
                ("with_book", r.ctx.per_grid(known.len())),
                (
                    "share_over_half_of_10pct_band",
                    float(known.iter().filter(|k| k.0 > 0.5).count()) / float(known.len()),
                ),
                (
                    "share_over_half_of_05pct_band",
                    float(thin.len()) / float(known.len()),
                ),
                (
                    "usd_of_those_own_price",
                    thin.iter().sum::<f64>() / r.ctx.grids,
                ),
                (
                    "median_lot_over_05pct_band",
                    near.get(near.len() / 2).copied().unwrap_or(f64::NAN),
                ),
            ] {
                num(&mut l, column, v);
            }
            l
        })
        .collect()
}

fn refused_table(r: &Read<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    for (price, name) in AT {
        for (book, lots) in [("all", &r.all), ("list", &r.list)] {
            let t = priced(lots, price, r.gaps);
            for (side, sd) in SIDES {
                let refused: Vec<&Trade> = t
                    .iter()
                    .filter(|x| (sd == 0 || x.sd == sd) && !x.taken)
                    .collect();
                let mut l = Line::new();
                put(&mut l, "price", name);
                put(&mut l, "book", book);
                put(&mut l, "side", side);
                num(&mut l, "refused", r.ctx.per_grid(refused.len()));
                num(
                    &mut l,
                    "their_usd",
                    refused.iter().map(|x| usd_of(x)).sum::<f64>() / r.ctx.grids,
                );
                lines.push(l);
            }
        }
    }
    lines
}

/// PS-1505 row 7 as PS-1506 reads it: longs of one run beside shorts of another, and the choice of two months read on the third.
fn four_table(r: &Read<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    for (price, name) in AT {
        let books: Vec<(String, Vec<Trade>)> = [("all", &r.all), ("list", &r.list)]
            .into_iter()
            .flat_map(|(longs, l)| {
                [("all", &r.all), ("list", &r.list)]
                    .into_iter()
                    .map(move |(shorts, s)| {
                        let lots: Vec<&Lot> = l
                            .iter()
                            .filter(|x| x.trade.sd > 0)
                            .chain(s.iter().filter(|x| x.trade.sd < 0))
                            .copied()
                            .collect();
                        (
                            format!("longs_{longs}_shorts_{shorts}"),
                            priced(&lots, price, r.gaps),
                        )
                    })
            })
            .collect();
        for (book, t) in &books {
            let mut l = Line::new();
            put(&mut l, "price", name);
            put(&mut l, "book", book);
            put(&mut l, "read", "whole");
            money_columns(r, &mut l, &taken(t, 0));
            lines.push(l);
        }
        for (held, month) in MONTHS {
            let chosen = books
                .iter()
                .map(|(book, t)| {
                    let other: f64 = taken(t, 0)
                        .iter()
                        .filter(|x| month_of(x.t_out) != month)
                        .map(|x| usd_of(x))
                        .sum();
                    (other, book, t)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, book, t)) = chosen {
                let mut l = Line::new();
                put(&mut l, "price", name);
                put(&mut l, "book", book);
                put(&mut l, "read", format!("chosen_without_{held}"));
                money_columns(r, &mut l, &of_month(&taken(t, 0), month));
                lines.push(l);
            }
        }
    }
    lines
}

/// PS-1505 row 8, PS-1506 row 10: what is outside the list, with the bands; the longs of November by coin and by ten days.
fn outside_tables(r: &Read<'_>) -> (Vec<Line>, Vec<Line>) {
    let (mut bands, mut november) = (Vec::new(), Vec::new());
    let cell = r.a.cell;
    for (price, name) in AT {
        let all = priced(&r.all, price, r.gaps);
        let own = priced(&r.some(&r.all, |a| !a.ours), price, r.gaps);
        for (side, sd) in [("long", 1i8), ("short", -1)] {
            let part: Vec<&Trade> = taken(&all, sd)
                .into_iter()
                .filter(|t| !r.attr(cell, t).ours)
                .collect();
            for (book, t) in [("part", part), ("own", taken(&own, sd))] {
                let mut l = Line::new();
                put(&mut l, "price", name);
                put(&mut l, "side", side);
                put(&mut l, "book", book);
                money_columns(r, &mut l, &t);
                for (month, m) in MONTHS {
                    let (_, lo, hi) = month_band(r.ctx, &t, &[], m);
                    num(&mut l, format!("{month}_lo"), lo);
                    num(&mut l, format!("{month}_hi"), hi);
                }
                let word = match sd {
                    1 if r.band(&t).2 < 0.0 => "a cut of the longs is proposed",
                    1 => "not seen, nothing is cut",
                    _ => "-",
                };
                put(&mut l, "word", word);
                if sd > 0 && book == "part" {
                    let nov = of_month(&t, MONTHS.get(1).map_or(0, |m| m.1));
                    november.extend(november_lines(r, name, &nov));
                }
                bands.push(l);
            }
        }
    }
    (bands, november)
}

fn november_lines(r: &Read<'_>, price: &str, t: &[&Trade]) -> Vec<Line> {
    let line = |cut: &str, key: String, of: &[&&Trade]| {
        let mut l = Line::new();
        put(&mut l, "price", price);
        put(&mut l, "cut", cut);
        put(&mut l, "key", key);
        num(&mut l, "trades", r.ctx.per_grid(of.len()));
        num(
            &mut l,
            "usd",
            of.iter().map(|x| usd_of(x)).sum::<f64>() / r.ctx.grids,
        );
        l
    };
    let mut coins: BTreeMap<String, Vec<&&Trade>> = BTreeMap::new();
    let mut tens: BTreeMap<u32, Vec<&&Trade>> = BTreeMap::new();
    for x in t {
        coins.entry(x.coin.clone()).or_default().push(x);
        let day = chrono::DateTime::from_timestamp_millis(x.t_out + GMT4)
            .map_or(1, |d| chrono::Datelike::day(&d));
        tens.entry(((day - 1) / 10).min(2)).or_default().push(x);
    }
    let mut out: Vec<Line> = tens
        .into_iter()
        .map(|(k, v)| line("ten_days", format!("from_{}", k * 10 + 1), &v))
        .collect();
    out.extend(coins.into_iter().map(|(k, v)| line("coin", k, &v)));
    out
}

/// Stops on a book store that does not cover the walk: every lot the walk priced has its exit's hour there (or the hour is marked
/// missing). A store that lost hours answers nothing for them and the tables come out different without a word.
/// The books the tables read of a lot (coin, walked exit, order's arrival), as (coin, time) moments.
pub(super) fn moments<'a>(
    lots: impl Iterator<Item = (&'a str, Option<i64>, Option<i64>)>,
) -> Vec<(String, i64)> {
    lots.flat_map(|(coin, exit, arrival)| {
        [exit, arrival]
            .into_iter()
            .flatten()
            .map(move |t| (coin.to_string(), t))
    })
    .collect()
}

pub(super) fn covered(
    books: &pipeline::Opts,
    walked: impl Iterator<Item = (String, i64)>,
) -> Result<()> {
    let jobs = pipeline::jobs(walked.map(|(coin, t)| (coin, t.div_euclid(HOUR_MS), t)));
    let mut unseen = Vec::new();
    for j in &jobs {
        if pipeline::missing(std::slice::from_ref(j), books)? > 0 {
            unseen.push(format!("{} at {:?} ms", j.coin, j.queries));
        }
    }
    ensure!(
        unseen.is_empty(),
        "the book store {} does not cover the walk: {} of {} coin-hours of walked exits and order arrivals are not in it: {}",
        books.store.display(),
        unseen.len(),
        jobs.len(),
        unseen.iter().take(10).cloned().collect::<Vec<_>>().join("; ")
    );
    Ok(())
}

pub(super) fn write(
    args: &FlightArgs,
    a: &AllArgs,
    lots: &[Lot],
    orders: &[Order],
    cells: &[Cell],
    gaps: &Charges,
    ctx: &Ctx,
) -> Result<()> {
    let of = |id: u32| lots.iter().filter(|l| l.cell == id).collect::<Vec<_>>();
    let r = Read {
        a,
        ctx,
        gaps,
        attrs: attributes(args, a, lots)?,
        all: of(a.cell),
        list: of(a.list),
    };
    ensure!(
        !r.all.is_empty() && !r.list.is_empty(),
        "no lots of cell {} or {}",
        a.cell,
        a.list
    );
    let count = |keep: fn(&Attr) -> bool| r.some(&r.all, keep).len();
    println!(
        "all: {} lots, list {} lots; of all: ours {}, no volume {}, no rank {}, no NATR {}, no book at the exit {}, tape not read {}",
        r.all.len(),
        r.list.len(),
        count(|a| a.ours),
        count(|a| a.vol.is_none()),
        count(|a| a.rank == 0),
        count(|a| a.natr.is_none()),
        count(|a| a.depth.is_none()),
        count(|a| !a.ratio.iter().all(|v| v.is_finite())),
    );
    let (outside, november) = outside_tables(&r);
    for (name, lines) in [
        ("all-main.tsv", main_table(&r)),
        ("all-volume.tsv", volume_table(&r)),
        ("all-rows.tsv", rows_table(&r)),
        ("all-fill.tsv", fill_table(&r)),
        ("all-depth.tsv", depth_table(&r)),
        ("all-refused.tsv", refused_table(&r)),
        ("all-four.tsv", four_table(&r)),
        ("all-outside.tsv", outside),
        ("all-november.tsv", november),
    ] {
        let p = args.out.join(name);
        std::fs::write(&p, table(&lines)).with_context(|| format!("write {}", p.display()))?;
    }
    if !a.resting.is_empty() {
        deposit::write(&args.out, &a.resting, &r, lots, orders, cells)?;
    }
    Ok(())
}

#[path = "all_deposit.rs"]
mod deposit;

#[cfg(test)]
#[path = "all_coins_tests.rs"]
mod tests;
