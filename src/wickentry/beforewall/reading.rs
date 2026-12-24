//! `new-highs before-wall-reading`: the tables of H-537's steps 1 - 5 over the lots of `before-wall-exits`: the owner's set, the stops, one 500 $ deposit, the line of the false walls, the neighbours, the joint
//! book with the live rule, what the price did after, and the page's two words.

use super::exits::{BLOCK_DAYS, FIRST_DAY, QUIET_MS};
use super::{wall_name, FALSE_ON, WALLS};
use crate::wickentry::newhighs::bound::num;
use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::stats::{bootstrap, quantile, Rng, DRAWS, SEED};
use crate::wickentry::newhighs::tables::bounds;
use crate::wickentry::newhighs::tsv;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::Result;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::PathBuf;

pub(super) const DEPOSIT: f64 = 500.0;
/// 1 October - 18 December.
const DAYS: i64 = 79;
/// The live rule's four grids: its bars start this many ms into the second (`phase` of its lots).
const GRIDS: [i64; 4] = [0, 250, 500, 750];
/// 1 November, 1 December, and the first day of the second half (9 November).
pub(super) const NOVEMBER: i64 = 20_758;
pub(super) const DECEMBER: i64 = 20_788;
const SECOND_HALF: i64 = 20_766;

#[derive(clap::Args, Debug)]
pub struct ReadingArgs {
    /// `lots.tsv` of `before-wall-exits`
    #[arg(long)]
    pub lots: PathBuf,
    /// `after.tsv` of `before-wall-exits`
    #[arg(long)]
    pub after: PathBuf,
    /// the live rule's lots (cell 1504, mended exits)
    #[arg(long)]
    pub live: PathBuf,
    #[arg(long)]
    pub exinfo: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Lot {
    pub(super) coin: String,
    pub(super) wall: String,
    pub(super) place: String,
    pub(super) rule: String,
    pub(super) how: String,
    pub(super) sd: i8,
    pub(super) arm: i64,
    pub(super) t_in: i64,
    pub(super) t_out: i64,
    pub(super) price: f64,
    pub(super) r: f64,
    pub(super) size: f64,
    pub(super) usd: f64,
    pub(super) mfe: f64,
    pub(super) mae: f64,
    pub(super) beyond: f64,
    pub(super) fine: bool,
    pub(super) blow: Option<f64>,
    pub(super) refused: i64,
}

impl Lot {
    fn day(&self) -> i64 {
        self.t_in.div_euclid(DAY_MS)
    }
    fn block(&self) -> i64 {
        (self.day() - FIRST_DAY).div_euclid(BLOCK_DAYS)
    }
}

fn read_lots(a: &ReadingArgs) -> Result<Vec<Lot>> {
    let table = tsv::read(&a.lots)?;
    table.require(&[
        "coin",
        "wall",
        "place_pct",
        "rule",
        "t_in",
        "r",
        "usd",
        "how",
    ])?;
    Ok(table
        .rows()
        .map(|r| Lot {
            coin: r.str("coin").to_string(),
            wall: r.str("wall").to_string(),
            place: r.str("place_pct").to_string(),
            rule: r.str("rule").to_string(),
            how: r.str("how").to_string(),
            sd: if r.i("sd") > 0 { 1 } else { -1 },
            arm: r.i("arm_ms"),
            t_in: r.i("t_in"),
            t_out: r.i("t_out"),
            price: f64_from_i64(r.i("price")) / 1e8,
            r: r.f("r").unwrap_or(0.0),
            size: r.f("size").unwrap_or(0.0),
            usd: r.f("usd").unwrap_or(0.0),
            mfe: r.f("mfe_pct").unwrap_or(0.0),
            mae: r.f("mae_pct").unwrap_or(0.0),
            beyond: r.f("beyond_pct").unwrap_or(0.0),
            fine: r.i("fine") > 0,
            blow: r.f("blow_pct"),
            refused: r.i("moves_refused"),
        })
        .collect())
}

/// The 95 % band of the mean R, the clusters drawn again.
fn band<K: std::hash::Hash + Eq + Ord>(
    lots: &[&Lot],
    key: impl Fn(&Lot) -> K,
) -> (Option<f64>, Option<f64>) {
    let mut by: BTreeMap<K, [f64; 4]> = BTreeMap::new();
    for l in lots {
        let c = by.entry(key(l)).or_insert([0.0; 4]);
        c[0] += l.r;
        c[1] += 1.0;
    }
    let clusters: Vec<[f64; 4]> = by.into_values().collect();
    let draws = bootstrap(&clusters, |s| (s[1] > 0.0).then(|| s[0] / s[1]));
    (quantile(&draws, 0.025), quantile(&draws, 0.975))
}

pub(super) fn by_blocks(lots: &[&Lot]) -> (Option<f64>, Option<f64>) {
    band(lots, Lot::block)
}

pub(super) fn by_coin_days(lots: &[&Lot]) -> (Option<f64>, Option<f64>) {
    band(lots, |l| (l.coin.clone(), l.day()))
}

/// The wider of the two bands.
pub(super) fn wider(
    a: (Option<f64>, Option<f64>),
    b: (Option<f64>, Option<f64>),
) -> (Option<f64>, Option<f64>) {
    let width = |x: (Option<f64>, Option<f64>)| x.0.zip(x.1).map_or(0.0, |(lo, hi)| hi - lo);
    if width(a) >= width(b) {
        a
    } else {
        b
    }
}

pub(super) fn mean(v: impl Iterator<Item = f64>) -> Option<f64> {
    let (s, n) = v.fold((0.0, 0usize), |(s, n), x| (s + x, n + 1));
    (n > 0).then(|| s / f64_from_usize(n))
}

fn at_share(mut v: Vec<f64>, q: f64) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    quantile(&v, q)
}

/// The deepest fall of the running $ of the lots in the order of their exits.
fn drawdown(lots: &[&Lot]) -> f64 {
    let mut v: Vec<(i64, f64)> = lots.iter().map(|l| (l.t_out, l.usd)).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    let (mut sum, mut top, mut deep) = (0.0f64, 0.0f64, 0.0f64);
    for (_, x) in v {
        sum += x;
        top = top.max(sum);
        deep = deep.max(top - sum);
    }
    deep
}

/// Of the daily $ over the 79 days, a year of 365.
fn sharpe(lots: &[&Lot]) -> Option<f64> {
    let mut by: BTreeMap<i64, f64> = BTreeMap::new();
    for l in lots {
        *by.entry(l.t_out.div_euclid(DAY_MS)).or_insert(0.0) += l.usd;
    }
    let n = f64_from_i64(DAYS);
    let m = by.values().sum::<f64>() / n;
    let empty = f64_from_i64(DAYS) - f64_from_usize(by.len());
    let var =
        (by.values().map(|x| (x - m) * (x - m)).sum::<f64>() + empty.max(0.0) * m * m) / (n - 1.0);
    (var > 0.0).then(|| m / var.sqrt() * 365.0f64.sqrt())
}

pub(super) const HEADER: &str = "set\tlots\tcoins\tcoin_days\tmean_r\tlo_3d_blocks\thi_3d_blocks\tlo_coin_days\thi_coin_days\tsum_r\tusd\tpct_of_500\tdrawdown_usd\tsharpe\twon_pct\tplus_over_minus\tmean_win_usd\tmean_loss_usd\tworst_usd\tmfe_med_pct\tmfe_max_pct\tmae_med_pct\tmae_p90_pct\tmae_worst_pct\tstopped_pct\tlong\tshort\n";

/// The owner's set of a list of lots, one line.
pub(super) fn line(out: &mut String, set: &str, lots: &[&Lot]) {
    let n = lots.len();
    let coins: HashSet<&str> = lots.iter().map(|l| l.coin.as_str()).collect();
    let coin_days: HashSet<(&str, i64)> = lots.iter().map(|l| (l.coin.as_str(), l.day())).collect();
    let (b, c) = (by_blocks(lots), by_coin_days(lots));
    let usd: f64 = lots.iter().map(|l| l.usd).sum();
    let wins: f64 = lots.iter().map(|l| l.usd.max(0.0)).sum();
    let losses: f64 = lots.iter().map(|l| (-l.usd).max(0.0)).sum();
    let share = |k: usize| (n > 0).then(|| f64_from_usize(k) / f64_from_usize(n) * 100.0);
    let won = lots.iter().filter(|l| l.usd > 0.0).count();
    let stopped = lots.iter().filter(|l| l.how == "stop").count();
    let long = lots.iter().filter(|l| l.sd > 0).count();
    let cells = [
        mean(lots.iter().map(|l| l.r)),
        b.0,
        b.1,
        c.0,
        c.1,
        Some(lots.iter().map(|l| l.r).sum()),
        Some(usd),
        Some(usd / DEPOSIT * 100.0),
        Some(drawdown(lots)),
        sharpe(lots),
        share(won),
        (losses > 0.0).then(|| wins / losses),
        mean(lots.iter().filter(|l| l.usd > 0.0).map(|l| l.usd)),
        mean(lots.iter().filter(|l| l.usd <= 0.0).map(|l| l.usd)),
        lots.iter().map(|l| l.usd).reduce(f64::min),
        at_share(lots.iter().map(|l| l.mfe).collect(), 0.5),
        lots.iter().map(|l| l.mfe).reduce(f64::max),
        at_share(lots.iter().map(|l| l.mae).collect(), 0.5),
        // the 90th of 100 counted from the mildest: the tenth lowest
        at_share(lots.iter().map(|l| l.mae).collect(), 0.1),
        lots.iter().map(|l| l.mae).reduce(f64::min),
        share(stopped),
    ];
    let _ = write!(out, "{set}\t{n}\t{}\t{}", coins.len(), coin_days.len());
    for x in cells {
        let _ = write!(out, "\t{}", num(x));
    }
    let _ = writeln!(out, "\t{long}\t{}", n - long);
}

/// The coin and the day with the most fills.
fn largest(lots: &[&Lot]) -> (String, i64) {
    let mut coins: BTreeMap<&str, usize> = BTreeMap::new();
    let mut days: BTreeMap<i64, usize> = BTreeMap::new();
    for l in lots {
        *coins.entry(l.coin.as_str()).or_insert(0) += 1;
        *days.entry(l.day()).or_insert(0) += 1;
    }
    (
        coins
            .iter()
            .max_by_key(|x| *x.1)
            .map_or(String::new(), |x| (*x.0).to_string()),
        days.iter().max_by_key(|x| *x.1).map_or(0, |x| *x.0),
    )
}

/// The lots the live rule's 60 s of quiet would have left.
fn quiet<'a>(lots: &[&'a Lot]) -> Vec<&'a Lot> {
    let mut sorted = lots.to_vec();
    sorted.sort_by_key(|l| l.t_in);
    let mut until: HashMap<(&str, i8), i64> = HashMap::new();
    let mut out = Vec::new();
    for l in sorted {
        let key = (l.coin.as_str(), l.sd);
        if until.get(&key).is_some_and(|&t| l.arm < t) {
            continue;
        }
        until.insert(key, l.t_out + QUIET_MS);
        out.push(l);
    }
    out
}

/// All but the `k` lots with the largest R.
fn without_best<'a>(lots: &[&'a Lot], k: usize) -> Vec<&'a Lot> {
    let mut sorted = lots.to_vec();
    sorted.sort_by(|a, b| b.r.total_cmp(&a.r));
    sorted.into_iter().skip(k).collect()
}

fn subsets<'a>(main: &[&'a Lot]) -> Vec<(String, Vec<&'a Lot>)> {
    let (coin, day) = largest(main);
    let pick = |f: &dyn Fn(&Lot) -> bool| -> Vec<&'a Lot> {
        main.iter().copied().filter(|l| f(l)).collect()
    };
    vec![
        ("all".into(), pick(&|_| true)),
        ("falls (we buy)".into(), pick(&|l| l.sd > 0)),
        ("rises (we sell)".into(), pick(&|l| l.sd < 0)),
        ("1 Oct - 8 Nov".into(), pick(&|l| l.day() < SECOND_HALF)),
        ("9 Nov - 18 Dec".into(), pick(&|l| l.day() >= SECOND_HALF)),
        ("October".into(), pick(&|l| l.day() < NOVEMBER)),
        (
            "November".into(),
            pick(&|l| (NOVEMBER..DECEMBER).contains(&l.day())),
        ),
        ("December".into(), pick(&|l| l.day() >= DECEMBER)),
        (format!("without {coin}"), pick(&|l| l.coin != coin)),
        (format!("without day {day}"), pick(&|l| l.day() != day)),
        ("fine step".into(), pick(&|l| l.fine)),
        ("other step".into(), pick(&|l| !l.fine)),
        ("with 60 s of quiet".into(), quiet(main)),
        (
            "without refused-move fills".into(),
            pick(&|l| l.refused == 0),
        ),
        ("without the 10 best lots".into(), without_best(main, 10)),
    ]
}

/// Take a lot only while the open notional fits the deposit times `lever`; the taken ones.
pub(super) fn deposit<'a>(lots: &[&'a Lot], lever: f64) -> Vec<&'a Lot> {
    let mut sorted = lots.to_vec();
    sorted.sort_by_key(|l| l.t_in);
    let mut open: Vec<(i64, f64)> = Vec::new();
    let mut out = Vec::new();
    for l in sorted {
        open.retain(|&(until, _)| until > l.t_in);
        let held: f64 = open.iter().map(|x| x.1).sum();
        if held + l.size <= DEPOSIT * lever {
            open.push((l.t_out, l.size));
            out.push(l);
        }
    }
    out
}

fn stops_table(sets: &[(String, Vec<&Lot>)]) -> String {
    let mut out = String::from(
        "set\tlots\tstopped\tstopped_r_median\tstopped_r_90th_of_100_worse\tstopped_r_worst\tfilled_beyond_stop_over_0.5_pct\tbeyond_median_pct\tbeyond_worst_pct\n",
    );
    for (name, lots) in sets {
        let hit: Vec<&&Lot> = lots.iter().filter(|l| l.how == "stop").collect();
        let r: Vec<f64> = hit.iter().map(|l| l.r).collect();
        let beyond: Vec<f64> = hit.iter().map(|l| l.beyond).collect();
        let _ = writeln!(
            out,
            "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            lots.len(),
            hit.len(),
            num(at_share(r.clone(), 0.5)),
            num(at_share(r.clone(), 0.1)),
            num(r.iter().copied().reduce(f64::min)),
            beyond.iter().filter(|&&x| x > 0.5).count(),
            num(at_share(beyond.clone(), 0.5)),
            num(beyond.iter().copied().reduce(f64::max)),
        );
    }
    out
}

/// By wall of the line (0 = true): the sum of R, the lots and the stopped ones of a cluster.
type Cluster = [[f64; 3]; 6];

/// How far from the mark a wall stands on a coin of the 15 % bound, %.
fn depth(wall: usize) -> f64 {
    ((FALSE_ON - WALLS.get(wall).copied().unwrap_or(0.0)) * 1000.0).round() / 10.0
}

/// The line through the false walls (weighted by their lots), read at the true wall's depth; and the true wall less that.
fn above_line(tot: &Cluster, col: usize) -> Option<(f64, f64)> {
    let points: Vec<(f64, f64, f64)> = tot
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, c)| c[1] > 0.0)
        .map(|(w, c)| (depth(w), c.get(col).copied().unwrap_or(0.0) / c[1], c[1]))
        .collect();
    let n: f64 = points.iter().map(|p| p.2).sum();
    let mx = points.iter().map(|p| p.0 * p.2).sum::<f64>() / n;
    let my = points.iter().map(|p| p.1 * p.2).sum::<f64>() / n;
    let var: f64 = points.iter().map(|p| p.2 * (p.0 - mx) * (p.0 - mx)).sum();
    let cov: f64 = points.iter().map(|p| p.2 * (p.0 - mx) * (p.1 - my)).sum();
    let here = tot.first().filter(|c| c[1] > 0.0)?;
    let there = (var > 0.0).then(|| my + cov / var * (depth(0) - mx))?;
    Some((there, here.get(col)? / here[1] - there))
}

/// The band of "the true wall less the line", the clusters drawn again, all walls of a cluster together.
fn line_band<K: Ord>(
    lots: &[&Lot],
    col: usize,
    key: impl Fn(&Lot) -> K,
) -> (Option<f64>, Option<f64>) {
    let mut by: BTreeMap<K, Cluster> = BTreeMap::new();
    for l in lots {
        let Some(w) = (0..WALLS.len()).find(|&w| wall_name(w) == l.wall) else {
            continue;
        };
        if let Some(c) = by.entry(key(l)).or_insert([[0.0; 3]; 6]).get_mut(w) {
            c[0] += l.r;
            c[1] += 1.0;
            c[2] += f64::from(u8::from(l.how == "stop"));
        }
    }
    let clusters: Vec<Cluster> = by.into_values().collect();
    let mut rng = Rng(SEED);
    let mut draws = Vec::with_capacity(DRAWS);
    for _ in 0..DRAWS {
        let mut tot: Cluster = [[0.0; 3]; 6];
        for _ in 0..clusters.len() {
            if let Some(c) = clusters.get(rng.below(clusters.len())) {
                for (a, b) in tot.iter_mut().zip(c) {
                    for (x, y) in a.iter_mut().zip(b) {
                        *x += y;
                    }
                }
            }
        }
        draws.extend(above_line(&tot, col).map(|x| x.1));
    }
    draws.sort_by(f64::total_cmp);
    (quantile(&draws, 0.025), quantile(&draws, 0.975))
}

/// The true wall less the line in R: the number and the wider band.
struct Above {
    diff: Option<f64>,
    band: (Option<f64>, Option<f64>),
}

fn line_table(same: &[&Lot]) -> (String, Above) {
    let mut out = String::from(
        "wall\tdepth_pct\tlots\tmean_r\tlo_3d_blocks\thi_3d_blocks\tlo_coin_days\thi_coin_days\tstopped_pct\tblow_median_pct\tmean_usd\n",
    );
    let mut tot: Cluster = [[0.0; 3]; 6];
    for w in 0..WALLS.len() {
        let set: Vec<&Lot> = same
            .iter()
            .copied()
            .filter(|l| l.wall == wall_name(w))
            .collect();
        let (b, c) = (by_blocks(&set), by_coin_days(&set));
        let stopped = set.iter().filter(|l| l.how == "stop").count();
        if let Some(x) = tot.get_mut(w) {
            *x = [
                set.iter().map(|l| l.r).sum(),
                f64_from_usize(set.len()),
                f64_from_usize(stopped),
            ];
        }
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            wall_name(w),
            depth(w),
            set.len(),
            num(mean(set.iter().map(|l| l.r))),
            num(b.0),
            num(b.1),
            num(c.0),
            num(c.1),
            num((!set.is_empty())
                .then(|| f64_from_usize(stopped) / f64_from_usize(set.len()) * 100.0)),
            num(at_share(set.iter().filter_map(|l| l.blow).collect(), 0.5)),
            num(mean(set.iter().map(|l| l.usd))),
        );
    }
    out.push_str("\nnumber\tline_at_true_depth\ttrue_less_line\tlo_3d_blocks\thi_3d_blocks\tlo_coin_days\thi_coin_days\n");
    let mut above = Above {
        diff: None,
        band: (None, None),
    };
    for (name, col, scale) in [("mean R", 0, 1.0), ("stopped share %", 2, 100.0)] {
        let got = above_line(&tot, col);
        let blocks = line_band(same, col, Lot::block);
        let days = line_band(same, col, |l| (l.coin.clone(), l.day()));
        let at = |x: Option<f64>| num(x.map(|v| v * scale));
        let _ = writeln!(
            out,
            "{name}\t{}\t{}\t{}\t{}\t{}\t{}",
            at(got.map(|x| x.0)),
            at(got.map(|x| x.1)),
            at(blocks.0),
            at(blocks.1),
            at(days.0),
            at(days.1),
        );
        if col == 0 {
            above = Above {
                diff: got.map(|x| x.1),
                band: wider(blocks, days),
            };
        }
    }
    (out, above)
}

/// The live rule's lots of one grid, as lots of this table.
fn live_lots(path: &std::path::Path, grid: i64) -> Result<Vec<Lot>> {
    let table = tsv::read(path)?;
    table.require(&[
        "coin", "sd", "phase", "t_in_ms", "t_out_ms", "p_in", "size_usd", "usd_real",
    ])?;
    Ok(table
        .rows()
        .filter(|r| r.i("phase") == grid)
        .map(|r| Lot {
            coin: r.str("coin").to_string(),
            sd: if r.i("sd") > 0 { 1 } else { -1 },
            t_in: r.i("t_in_ms"),
            t_out: r.i("t_out_ms"),
            price: r.f("p_in").unwrap_or(0.0),
            size: r.f("size_usd").unwrap_or(0.0),
            usd: r.f("usd_real").unwrap_or(0.0),
            ..Lot::default()
        })
        .collect())
}

fn book_line(out: &mut String, grid: i64, book: &str, money: &str, lots: &[&Lot], base_dd: f64) {
    let usd: f64 = lots.iter().map(|l| l.usd).sum();
    let dd = drawdown(lots);
    let wins: f64 = lots.iter().map(|l| l.usd.max(0.0)).sum();
    let losses: f64 = lots.iter().map(|l| (-l.usd).max(0.0)).sum();
    let _ = writeln!(
        out,
        "{grid}\t{book}\t{money}\t{}\t{}\t{}\t{}\t{}\t{}",
        lots.len(),
        num(Some(usd)),
        num(Some(dd)),
        num((dd > 0.0).then(|| usd * base_dd / dd)),
        num(sharpe(lots)),
        num((losses > 0.0).then(|| wins / losses)),
    );
}

/// Our fills where the live rule holds, or held under 60 s ago, a lot of the coin and side (the last one entered): who entered better, who first.
fn pairs_line(pairs: &mut String, grid: i64, ours: &[&Lot], theirs: &[&Lot]) {
    let mut by: HashMap<(&str, i8), Vec<&Lot>> = HashMap::new();
    for &l in theirs {
        by.entry((l.coin.as_str(), l.sd)).or_default().push(l);
    }
    // the live lot open, or closed under 60 s ago, at our fill: the last one entered
    let met: Vec<(&Lot, &Lot)> = ours
        .iter()
        .filter_map(|&o| {
            by.get(&(o.coin.as_str(), o.sd))?
                .iter()
                .filter(|l| l.t_in <= o.t_in && o.t_in <= l.t_out + QUIET_MS)
                .max_by_key(|l| l.t_in)
                .map(|&l| (o, l))
        })
        .collect();
    let gain: Vec<f64> = met
        .iter()
        .map(|(o, l)| f64::from(o.sd) * (l.price - o.price) / l.price * 100.0)
        .collect();
    let _ = writeln!(
        pairs,
        "{grid}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        ours.len(),
        met.len(),
        gain.iter().filter(|&&x| x > 0.0).count(),
        num(at_share(gain.clone(), 0.5)),
        num(mean(gain.iter().copied())),
        met.iter().filter(|(o, l)| l.t_in < o.t_in).count(),
        num(at_share(
            met.iter()
                .map(|(o, l)| f64_from_i64(o.t_in - l.t_in))
                .collect(),
            0.5
        )),
        num(Some(met.iter().map(|x| x.0.usd).sum())),
        num(Some(met.iter().map(|x| x.1.usd).sum())),
    );
}

/// The joint book with the live rule, grid by grid; and the fills where both hold a lot of one coin and side.
pub(super) fn joint(live_file: &std::path::Path, ours: &[&Lot]) -> Result<(String, String)> {
    let mut books = String::from(
        "grid\tbook\tmoney\tlots\tusd\tdrawdown_usd\tusd_at_live_drawdown\tsharpe\tplus_over_minus\n",
    );
    let mut pairs = String::from(
        "grid\tour_fills\twith_a_live_lot\tour_price_better\tbetter_by_median_pct\tbetter_by_mean_pct\tlive_first\tlive_earlier_median_ms\tour_usd_there\tlive_usd_there\n",
    );
    for grid in GRIDS {
        let live = live_lots(live_file, grid)?;
        let theirs: Vec<&Lot> = live.iter().collect();
        let mut both = theirs.clone();
        both.extend_from_slice(ours);
        for (money, lever) in [
            ("plain", None),
            ("500 $, 1x", Some(1.0)),
            ("500 $, 2x", Some(2.0)),
        ] {
            let take = |v: &[&'_ Lot]| -> Vec<Lot> {
                lever.map_or_else(
                    || v.iter().map(|&l| l.clone()).collect(),
                    |x| deposit(v, x).into_iter().cloned().collect(),
                )
            };
            let (l, o, j) = (take(&theirs), take(ours), take(&both));
            let base = drawdown(&l.iter().collect::<Vec<_>>());
            for (book, set) in [("live", &l), ("H-537", &o), ("both", &j)] {
                book_line(
                    &mut books,
                    grid,
                    book,
                    money,
                    &set.iter().collect::<Vec<_>>(),
                    base,
                );
            }
        }
        pairs_line(&mut pairs, grid, ours, &theirs);
    }
    Ok((books, pairs))
}

/// The moves 1, 10 and 60 s later, %.
type Moves = [Option<f64>; 3];

/// What the price did 1, 10 and 60 s after a strict fill, a print at the price that filled nothing, a refusal; our way, %.
fn after_table(a: &ReadingArgs) -> Result<String> {
    let table = tsv::read(&a.after)?;
    table.require(&["kind", "wall", "place_pct", "m1", "m10", "m60"])?;
    let mut by: BTreeMap<(String, String, String), Vec<Moves>> = BTreeMap::new();
    for r in table.rows() {
        let key = (
            r.str("wall").to_string(),
            r.str("place_pct").to_string(),
            r.str("kind").to_string(),
        );
        by.entry(key)
            .or_default()
            .push([r.f("m1"), r.f("m10"), r.f("m60")]);
    }
    let mut out = String::from("wall\tplace_pct\tkind\trows\tm1_median\tm1_mean\tm10_median\tm10_mean\tm60_median\tm60_mean\n");
    for ((wall, place, kind), rows) in &by {
        let _ = write!(out, "{wall}\t{place}\t{kind}\t{}", rows.len());
        for k in 0..3 {
            let v: Vec<f64> = rows
                .iter()
                .filter_map(|x| x.get(k).copied().flatten())
                .collect();
            let _ = write!(
                out,
                "\t{}\t{}",
                num(at_share(v.clone(), 0.5)),
                num(mean(v.iter().copied()))
            );
        }
        out.push('\n');
    }
    Ok(out)
}

/// The page's reading, each condition on its own line.
fn words(sets: &[(String, Vec<&Lot>)], above: &Above) -> String {
    let get = |i: usize| sets.get(i).map_or(&[][..], |x| x.1.as_slice());
    let r = |i: usize| mean(get(i).iter().map(|l| l.r));
    let all = get(0);
    let m = r(0);
    let b = wider(by_blocks(all), by_coin_days(all));
    let win = mean(all.iter().filter(|l| l.usd > 0.0).map(|l| l.usd));
    let loss = mean(all.iter().filter(|l| l.usd <= 0.0).map(|l| l.usd));
    // sets 3, 4: the halves; 8, 9: without the largest coin and day
    let same = |i: usize| m.zip(r(i)).is_some_and(|(x, y)| x > 0.0 && y > 0.0);
    let checks = [
        (
            "mean R above zero, wider band off zero",
            b.0.is_some_and(|lo| lo > 0.0),
        ),
        ("same sign in the first half", same(3)),
        ("same sign in the second half", same(4)),
        ("same sign without the largest coin", same(8)),
        ("same sign without the largest day", same(9)),
        (
            "mean win at least the mean loss, $",
            win.zip(loss).is_some_and(|(w, l)| w >= -l),
        ),
    ];
    let candidate = checks.iter().all(|x| x.1);
    let adds = above.diff.is_some_and(|d| d > 0.0) && above.band.0.is_some_and(|lo| lo > 0.0);
    let mut out = format!(
        "mean_r\t{}\nwider_band\t{}\t{}\nmean_win_usd\t{}\nmean_loss_usd\t{}\n",
        num(m),
        num(b.0),
        num(b.1),
        num(win),
        num(loss)
    );
    for (name, ok) in checks {
        let _ = writeln!(out, "check\t{name}\t{}", if ok { "yes" } else { "no" });
    }
    let _ = writeln!(
        out,
        "true_less_line\t{}\t{}\t{}\nword\tcandidate on seen days, for the engine and new days\t{}\nword\tthe wall adds\t{}",
        num(above.diff),
        num(above.band.0),
        num(above.band.1),
        if candidate { "yes" } else { "no" },
        if adds { "yes" } else { "no" },
    );
    out
}

pub fn run(a: &ReadingArgs) -> Result<()> {
    let bound = bounds(&a.exinfo)?;
    let lots = read_lots(a)?;
    let pick = |wall: &str, place: &str, rule: &str| -> Vec<&Lot> {
        lots.iter()
            .filter(|l| l.wall == wall && l.place == place && l.rule == rule)
            .collect()
    };
    let main = pick("true", "1.5", "main");
    let sets = subsets(&main);
    let mut main_table = HEADER.to_string();
    for (name, set) in &sets {
        line(&mut main_table, name, set);
    }
    let mut beside = vec![("main: 1.5 %, stop 0.5 %".to_string(), main.clone())];
    for place in ["0.5", "1", "2"] {
        beside.push((format!("place {place} %"), pick("true", place, "main")));
    }
    for rule in ["stop-0.25", "stop-1", "target"] {
        beside.push((rule.to_string(), pick("true", "1.5", rule)));
    }
    let mut neighbours = HEADER.to_string();
    for (name, set) in &beside {
        line(&mut neighbours, name, set);
    }
    let mut money = HEADER.to_string();
    line(&mut money, "plain sum", &main);
    for lever in [1.0, 2.0] {
        let taken = deposit(&main, lever);
        line(&mut money, &format!("500 $ deposit, {lever}x"), &taken);
    }
    let same: Vec<&Lot> = lots
        .iter()
        .filter(|l| {
            l.place == "1.5"
                && l.rule == "main"
                && bound
                    .get(&l.coin)
                    .is_some_and(|b| (b - FALSE_ON).abs() < 1e-9)
        })
        .collect();
    let (line_text, above) = line_table(&same);
    let (books, pairs) = joint(&a.live, &main)?;
    std::fs::create_dir_all(&a.out)?;
    for (name, text) in [
        ("main", main_table),
        ("neighbours", neighbours),
        ("deposit", money),
        ("stops", stops_table(&beside)),
        ("line", line_text),
        ("joint", books),
        ("pairs", pairs),
        ("after", after_table(a)?),
        ("words", words(&sets, &above)),
    ] {
        std::fs::write(a.out.join(format!("r-{name}.tsv")), text)?;
    }
    println!("lots\t{}\nmain\t{}", lots.len(), main.len());
    Ok(())
}
