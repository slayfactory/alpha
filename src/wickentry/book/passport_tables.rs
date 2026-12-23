//! The blind tables of `book passport` (`passport.rs`): coverage, spread between coins, 2.8 SE, rank correlations, the first days of a
//! coin against its later days, the borders of `load`, the question on the stored blows, `load` beside `stranger` by coin-day and
//! POWERUSDT day by day. None of them holds R, $ or an exit price of a lot.

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};

use super::super::noliq::boot;
use super::{
    date_str, ended_before, float, load_of, median, num, stranger_of, whoblow, Args, Ctx, Row,
    Table, AGE, BACK_AFTER_MS, BEHIND, CROWD, DAY_MS, EARLIER_MIN, GRIDS, LOAD, MARKS, MEMORY,
    RETURN, STRANGER,
};

/// The published spread of R.
const R_SPREAD: f64 = 1.7;
/// The border of `load` the page starts from.
const LOAD_BORDER: f64 = 1.3;
const BORDERS: [f64; 4] = [1.2, 1.3, 1.5, 2.0];
/// The coin that gave the idea, and 6 December.
const CASE: &str = "POWERUSDT";
const CASE_FROM: i64 = 20_793;
const CASE_TO: i64 = 20_805;
const DRAWS: usize = 4_000;
const SETS: [(&str, bool, i8); 4] = [
    ("fine", true, 0),
    ("fine_long", true, 1),
    ("fine_short", true, -1),
    ("every", false, 0),
];

/// Ranks with ties at their mean.
fn ranks(v: &[f64]) -> Vec<f64> {
    let mut ix: Vec<usize> = (0..v.len()).collect();
    let value = |i: usize| v.get(i).copied().unwrap_or(0.0);
    ix.sort_by(|&a, &b| value(a).total_cmp(&value(b)));
    let mut out = vec![0.0; v.len()];
    let mut i = 0;
    while i < ix.len() {
        let at = |k: usize| ix.get(k).map(|&j| value(j).to_bits());
        let mut j = i;
        while j + 1 < ix.len() && at(j + 1) == at(i) {
            j += 1;
        }
        let rank = f64::midpoint(float(i), float(j)) + 1.0;
        for k in i..=j {
            if let Some(slot) = ix.get(k).and_then(|&x| out.get_mut(x)) {
                *slot = rank;
            }
        }
        i = j + 1;
    }
    out
}

/// Spearman's rank correlation of the pairs.
pub(crate) fn rank_corr(pairs: &[(f64, f64)]) -> f64 {
    if pairs.len() < 3 {
        return f64::NAN;
    }
    let x = ranks(&pairs.iter().map(|p| p.0).collect::<Vec<_>>());
    let y = ranks(&pairs.iter().map(|p| p.1).collect::<Vec<_>>());
    let n = float(x.len());
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for (&a, &b) in x.iter().zip(&y) {
        xy += (a - mx) * (b - my);
        xx += (a - mx) * (a - mx);
        yy += (b - my) * (b - my);
    }
    xy / (xx * yy).sqrt()
}

/// `(day, x, y)` -> the ranks of x and y inside the day, centred and over the day's size.
pub(crate) fn day_ranks(rows: &[(i64, f64, f64)]) -> Vec<(f64, f64)> {
    let mut by: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        by.entry(r.0).or_default().push(i);
    }
    let mut out = vec![(0.0, 0.0); rows.len()];
    for ix in by.values() {
        let x: Vec<f64> = ix
            .iter()
            .filter_map(|&i| rows.get(i))
            .map(|r| r.1)
            .collect();
        let y: Vec<f64> = ix
            .iter()
            .filter_map(|&i| rows.get(i))
            .map(|r| r.2)
            .collect();
        let n = float(ix.len());
        let mid = f64::midpoint(n, 1.0);
        for ((&i, a), b) in ix.iter().zip(ranks(&x)).zip(ranks(&y)) {
            if let Some(slot) = out.get_mut(i) {
                *slot = ((a - mid) / n, (b - mid) / n);
            }
        }
    }
    out
}

/// The share of the values' spread that lies between coins.
pub(crate) fn between_share(v: &[(&str, f64)]) -> f64 {
    let n = float(v.len());
    let mean = v.iter().map(|x| x.1).sum::<f64>() / n;
    let mut by: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    for &(c, x) in v {
        let e = by.entry(c).or_default();
        e.0 += x;
        e.1 += 1.0;
    }
    let between: f64 = by.values().map(|&(s, k)| k * (s / k - mean).powi(2)).sum();
    let total: f64 = v.iter().map(|x| (x.1 - mean).powi(2)).sum();
    between / total
}

fn in_set(r: &Row, fine: bool, sd: i8) -> bool {
    (!fine || r.fine) && (sd == 0 || r.lot.sd == sd)
}

fn coins(v: &[&Row]) -> usize {
    v.iter()
        .map(|r| r.lot.coin.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

fn coin_days(v: &[&Row]) -> usize {
    v.iter()
        .map(|r| (r.lot.coin.as_str(), r.send.div_euclid(DAY_MS)))
        .collect::<BTreeSet<_>>()
        .len()
}

/// The value at or above which a lot is in the upper third of `v`, and at or below which in the lower.
pub(super) fn thirds(v: &[f64]) -> (f64, f64) {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let k = (s.len() / 3).max(1);
    let at = |i: usize| s.get(i).copied().unwrap_or(f64::NAN);
    (at(k - 1), at(s.len().saturating_sub(k)))
}

/// The two groups of the mark's test among the lots that have it: upper third against lower third by value; `load`: `with` against
/// `against` among the lots with a load of 1.3 and more.
fn groups<'r, 'a>(m: usize, v: &[&'r Row<'a>]) -> (Vec<&'r Row<'a>>, Vec<&'r Row<'a>>) {
    if m == LOAD {
        return v
            .iter()
            .copied()
            .filter(|r| r.v(m).is_some_and(|x| x >= LOAD_BORDER))
            .partition(|r| r.seen.with == Some(true));
    }
    let (low, high) = thirds(&v.iter().filter_map(|r| r.v(m)).collect::<Vec<_>>());
    let of = |keep: &dyn Fn(f64) -> bool| {
        v.iter()
            .copied()
            .filter(|r| r.v(m).is_some_and(keep))
            .collect()
    };
    // with ties the two groups never share a lot
    (of(&|x| x >= high && x > low), of(&|x| x <= low))
}

fn blind(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "passport-blind.tsv",
        "mark set lots_with lots_share coins coin_days between_coins_share median n_first n_second se28_by_lots se28_by_coin_days rank_depth rank_step rank_day_usd lookahead_violations latest_source_min_ms_before_send",
    );
    for (m, name) in MARKS.iter().enumerate() {
        for (set, fine, sd) in SETS {
            let pool: Vec<&Row> = rows.iter().filter(|r| in_set(r, fine, sd)).collect();
            let v: Vec<&Row> = pool.iter().copied().filter(|r| r.v(m).is_some()).collect();
            let (a, b) = groups(m, &v);
            // the four grids are one sample
            let se = |x: f64, y: f64| 2.8 * R_SPREAD * (1.0 / x + 1.0 / y).sqrt();
            let spread: Vec<(&str, f64)> = v
                .iter()
                .filter_map(|r| r.v(m).map(|x| (r.lot.coin.as_str(), x)))
                .collect();
            let against = |g: &dyn Fn(&Row) -> Option<f64>| {
                rank_corr(
                    &v.iter()
                        .filter_map(|r| Some((r.v(m)?, g(r)?)))
                        .collect::<Vec<_>>(),
                )
            };
            let seen = |r: &&Row| r.seen.values.get(m).map(|x| x.seen);
            let margin = v
                .iter()
                .filter_map(|r| seen(r).map(|s| r.send - s))
                .min()
                .map_or(f64::NAN, |x| float(usize::try_from(x.max(0)).unwrap_or(0)));
            let bad = v
                .iter()
                .filter(|r| seen(r).is_some_and(|s| s > r.send))
                .count();
            // memory is made of R: its own level is not printed
            let level = median(spread.iter().map(|x| x.1).collect())
                .filter(|_| m != MEMORY)
                .unwrap_or(f64::NAN);
            t.push(&[
                (*name).into(),
                set.into(),
                num(float(v.len()) / GRIDS),
                num(float(v.len()) / float(pool.len())),
                coins(&v).to_string(),
                coin_days(&v).to_string(),
                num(between_share(&spread)),
                num(level),
                num(float(a.len()) / GRIDS),
                num(float(b.len()) / GRIDS),
                num(se(float(a.len()) / GRIDS, float(b.len()) / GRIDS)),
                num(se(float(coin_days(&a)), float(coin_days(&b)))),
                num(against(&|r| r.seen.depth)),
                num(against(&|r| r.step)),
                num(against(&|r| r.day_usd)),
                bad.to_string(),
                num(margin),
            ]);
        }
    }
    t
}

fn cross(rows: &[Row]) -> Table {
    let mut t = Table::new("passport-cross.tsv", "mark other set rank_corr lots");
    for (m, name) in MARKS.iter().enumerate() {
        for (o, other) in MARKS.iter().enumerate().skip(m + 1) {
            for (set, fine, sd) in [SETS[0], SETS[3]] {
                let pairs: Vec<(f64, f64)> = rows
                    .iter()
                    .filter(|r| in_set(r, fine, sd))
                    .filter_map(|r| Some((r.v(m)?, r.v(o)?)))
                    .collect();
                t.push(&[
                    (*name).into(),
                    (*other).into(),
                    set.into(),
                    num(rank_corr(&pairs)),
                    num(float(pairs.len()) / GRIDS),
                ]);
            }
        }
    }
    t
}

/// The median of a coin's first half of lots (by time) against that of its later half, over the coins with 3 and more in each.
fn halves(rows: &[Row]) -> Table {
    let mut t = Table::new("passport-halves.tsv", "mark set coins rank_corr");
    for (m, name) in MARKS.iter().enumerate() {
        // `memory` over time is a reading of R; `age` only grows
        if m == MEMORY || m == AGE {
            continue;
        }
        for (set, fine, sd) in [SETS[0], SETS[3]] {
            let mut by: BTreeMap<&str, Vec<(i64, f64)>> = BTreeMap::new();
            for r in rows.iter().filter(|r| in_set(r, fine, sd)) {
                if let Some(x) = r.v(m) {
                    by.entry(r.lot.coin.as_str()).or_default().push((r.send, x));
                }
            }
            let pairs: Vec<(f64, f64)> = by
                .into_values()
                .filter_map(|mut v| {
                    v.sort_by_key(|x| x.0);
                    let cut = v.get(v.len() / 2)?.0;
                    let part = |later: bool| -> Vec<f64> {
                        v.iter()
                            .filter(|x| (x.0 >= cut) == later)
                            .map(|x| x.1)
                            .collect()
                    };
                    let (a, b) = (part(false), part(true));
                    // three lots of one grid at least: 12 of the four
                    (a.len() >= 12 && b.len() >= 12)
                        .then(|| Some((median(a)?, median(b)?)))
                        .flatten()
                })
                .collect();
            t.push(&[
                (*name).into(),
                set.into(),
                pairs.len().to_string(),
                num(rank_corr(&pairs)),
            ]);
        }
    }
    t
}

fn borders(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "passport-load-borders.tsv",
        "set border lots coins coin_days with against price_alone_with price_alone_against",
    );
    for (set, fine, sd) in SETS {
        for border in [0.0].into_iter().chain(BORDERS) {
            let v: Vec<&Row> = rows
                .iter()
                .filter(|r| in_set(r, fine, sd) && r.v(LOAD).is_some_and(|x| x >= border))
                .collect();
            let n =
                |k: &dyn Fn(&Row) -> bool| num(float(v.iter().filter(|r| k(r)).count()) / GRIDS);
            t.push(&[
                set.into(),
                num(border),
                n(&|_| true),
                coins(&v).to_string(),
                coin_days(&v).to_string(),
                n(&|r| r.seen.with == Some(true)),
                n(&|r| r.seen.with == Some(false)),
                n(&|r| r.seen.alone == Some(true)),
                n(&|r| r.seen.alone == Some(false)),
            ]);
        }
    }
    t
}

fn behind(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "passport-behind.tsv",
        "set lots_with_book lots_with_the_mark lots_stop_past_10pct coins_past age_ms_median age_ms_p90 age_ms_max",
    );
    for (set, fine, sd) in SETS {
        let v: Vec<&Row> = rows.iter().filter(|r| in_set(r, fine, sd)).collect();
        let far: Vec<&Row> = v.iter().copied().filter(|r| r.seen.far).collect();
        let mut age: Vec<i64> = v.iter().filter_map(|r| r.seen.book_age).collect();
        age.sort_unstable();
        let at = |q: usize| {
            age.get(age.len().saturating_sub(1) * q / 100)
                .map_or_else(|| "-".to_string(), ToString::to_string)
        };
        t.push(&[
            set.into(),
            num(float(age.len()) / GRIDS),
            num(float(v.iter().filter(|r| r.v(BEHIND).is_some()).count()) / GRIDS),
            num(float(far.len()) / GRIDS),
            coins(&far).to_string(),
            at(50),
            at(90),
            at(100),
        ]);
    }
    t
}

/// The page's question before test 3: does what a coin's earlier blows gave back order what its next one gives back, inside the day?
fn return_on_blows(ctx: &Ctx) -> Table {
    let mut names: Vec<&String> = ctx.gave.keys().collect();
    names.sort_unstable();
    let mut rows: Vec<(i64, f64, f64)> = Vec::new();
    let mut coin_of = Vec::new();
    for (c, name) in names.iter().enumerate() {
        let v = ctx.gave.get(*name).map_or(&[][..], Vec::as_slice);
        for g in v {
            let past = ended_before(v, g.t);
            if past.len() < EARLIER_MIN {
                continue;
            }
            if let Some(x) = median(past.iter().map(|p| p.share).collect()) {
                rows.push((g.t.div_euclid(DAY_MS), x, g.share));
                coin_of.push(c);
            }
        }
    }
    let k = coin_of.iter().collect::<BTreeSet<_>>().len();
    let mut sums = vec![[0.0; 3]; names.len()];
    for (&c, (a, b)) in coin_of.iter().zip(day_ranks(&rows)) {
        if let Some(s) = sums.get_mut(c) {
            s[0] += a * b;
            s[1] += a * a;
            s[2] += b * b;
        }
    }
    sums.retain(|s| s[1] > 0.0 || s[2] > 0.0);
    let rho = |w: &[f64]| {
        let mut s = [0.0; 3];
        for (v, &k) in sums.iter().zip(w) {
            for (a, b) in s.iter_mut().zip(v) {
                *a += k * b;
            }
        }
        s[0] / (s[1] * s[2]).sqrt()
    };
    let b = boot(sums.len(), DRAWS, 1125, rho);
    let all: usize = ctx.gave.values().map(Vec::len).sum();
    let days = rows.iter().map(|r| r.0).collect::<BTreeSet<_>>().len();
    let span = |f: fn(i64, i64) -> i64| {
        ctx.gave
            .values()
            .flatten()
            .map(|g| g.t)
            .reduce(f)
            .map_or_else(String::new, |t| date_str(t.div_euclid(DAY_MS)))
    };
    let mut t = Table::new(
        "passport-return-blows.tsv",
        "blows_with_a_share first_day last_day blows_tested coins days rank_corr_in_day band_low band_high share_of_draws_at_or_below_0 median_share",
    );
    t.push(&[
        all.to_string(),
        span(i64::min),
        span(i64::max),
        rows.len().to_string(),
        k.to_string(),
        days.to_string(),
        num(rho(&vec![1.0; sums.len()])),
        num(b[1]),
        num(b[2]),
        num(b[4]),
        num(median(rows.iter().map(|r| r.2).collect()).unwrap_or(f64::NAN)),
    ]);
    t
}

/// (coin, day) -> the loads and the strangeness of its lots
type ByCoinDay<'a> = BTreeMap<(&'a str, i64), (Vec<f64>, Vec<f64>)>;

/// Do `load` and `stranger` name the same days of the same coins? By coin-day of the lots, without the case coin.
fn agree(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "passport-agree.tsv",
        "set coin_days rank_corr rank_corr_inside_coins days_loaded days_strange both both_by_chance",
    );
    for (set, fine, sd) in [SETS[0], SETS[3]] {
        let mut by: ByCoinDay = BTreeMap::new();
        for r in rows
            .iter()
            .filter(|r| in_set(r, fine, sd) && r.lot.coin != CASE)
        {
            if let (Some(a), Some(b)) = (r.v(LOAD), r.v(STRANGER)) {
                let e = by
                    .entry((r.lot.coin.as_str(), r.send.div_euclid(DAY_MS)))
                    .or_default();
                e.0.push(a);
                e.1.push(b);
            }
        }
        let days: Vec<(&str, f64, f64)> = by
            .into_iter()
            .filter_map(|((c, _), (a, b))| Some((c, median(a)?, median(b)?)))
            .collect();
        let pairs: Vec<(f64, f64)> = days.iter().map(|d| (d.1, d.2)).collect();
        let mut mean: BTreeMap<&str, (f64, f64, f64)> = BTreeMap::new();
        for &(c, a, b) in &days {
            let e = mean.entry(c).or_default();
            e.0 += a;
            e.1 += b;
            e.2 += 1.0;
        }
        let inside: Vec<(f64, f64)> = days
            .iter()
            .filter_map(|&(c, a, b)| {
                let m = mean.get(c)?;
                (m.2 > 1.0).then(|| (a - m.0 / m.2, b - m.1 / m.2))
            })
            .collect();
        let (_, high) = thirds(&days.iter().map(|d| d.2).collect::<Vec<_>>());
        let loaded = days.iter().filter(|d| d.1 >= LOAD_BORDER).count();
        let strange = days.iter().filter(|d| d.2 >= high).count();
        let both = days
            .iter()
            .filter(|d| d.1 >= LOAD_BORDER && d.2 >= high)
            .count();
        t.push(&[
            set.into(),
            days.len().to_string(),
            num(rank_corr(&pairs)),
            num(rank_corr(&inside)),
            loaded.to_string(),
            strange.to_string(),
            both.to_string(),
            num(float(loaded) * float(strange) / float(days.len())),
        ]);
    }
    t
}

/// The case coin day by day from 6 December: every contract.
fn case(rows: &[Row], ctx: &Ctx) -> Table {
    let mut t = Table::new(
        "passport-power.tsv",
        "day lots_a_grid load_at_day_end price_since_low lots_load lots_with lots_against lots_stranger lots_crowd lots_return blows blows_stranger",
    );
    let snaps = ctx.snaps.get(CASE).map_or(&[][..], Vec::as_slice);
    let history = ctx.who.get(CASE).map_or(&[][..], Vec::as_slice);
    let opt = |x: Option<f64>| x.map_or_else(|| "-".to_string(), num);
    for day in CASE_FROM..=CASE_TO {
        let v: Vec<&Row> = rows
            .iter()
            .filter(|r| r.lot.coin == CASE && r.send.div_euclid(DAY_MS) == day)
            .collect();
        let mid = |m: usize| median(v.iter().filter_map(|r| r.v(m)).collect());
        let n = |w: bool| num(float(v.iter().filter(|r| r.seen.with == Some(w)).count()) / GRIDS);
        // `with` of a blow up: the price since the low rose
        let loading = load_of(snaps, (day + 1) * DAY_MS, 1.0);
        let (load, up) = (loading.load, loading.with);
        let blows: Vec<f64> = history
            .iter()
            .filter(|w| w.t0.div_euclid(DAY_MS) == day)
            .filter_map(|w| {
                let now = whoblow::Marks {
                    status: "ok",
                    t_e: w.t_e,
                    one: w.one,
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    orders: w.orders as usize,
                    ..whoblow::Marks::default()
                };
                stranger_of(history, &now, w.t0, w.t_e + BACK_AFTER_MS).v
            })
            .collect();
        t.push(&[
            date_str(day),
            num(float(v.len()) / GRIDS),
            opt(load.v),
            up.map_or_else(|| "-".into(), |u| if u { "up" } else { "down" }.to_string()),
            opt(mid(LOAD)),
            n(true),
            n(false),
            opt(mid(STRANGER)),
            opt(mid(CROWD)),
            opt(mid(RETURN)),
            history
                .iter()
                .filter(|w| w.t0.div_euclid(DAY_MS) == day)
                .count()
                .to_string(),
            opt(median(blows)),
        ]);
    }
    t
}

fn marks(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "passport-marks.tsv",
        "coin sd grid t_send fine load load_with price_alone_with behind behind_far book_age return stranger crowd memory storm hand age heal unload depth2 step day_usd",
    );
    let opt = |x: Option<f64>| x.map_or_else(|| "-".to_string(), |v| format!("{v:.6}"));
    let flag = |x: Option<bool>| x.map_or_else(|| "-".to_string(), |w| u8::from(w).to_string());
    for r in rows {
        let mut f = vec![
            r.lot.coin.clone(),
            r.lot.sd.to_string(),
            r.lot.phase.to_string(),
            r.send.to_string(),
            u8::from(r.fine).to_string(),
        ];
        for m in 0..MARKS.len() {
            f.push(opt(r.v(m)));
            if m == LOAD {
                f.push(flag(r.seen.with));
                f.push(flag(r.seen.alone));
            }
            if m == BEHIND {
                f.push(u8::from(r.seen.far).to_string());
                f.push(
                    r.seen
                        .book_age
                        .map_or_else(|| "-".to_string(), |a| a.to_string()),
                );
            }
        }
        f.push(opt(r.seen.depth));
        f.push(opt(r.step));
        f.push(opt(r.day_usd));
        t.push(&f);
    }
    t
}

/// Three lots of three coins a mark, with the raw inputs.
fn by_hand(rows: &[Row]) -> String {
    let mut text = String::new();
    for (m, name) in MARKS.iter().enumerate() {
        text.push_str(&format!("## {name}\n"));
        let mut seen = BTreeSet::new();
        for r in rows.iter().filter(|r| r.fine && r.v(m).is_some()) {
            if seen.len() == 3 {
                break;
            }
            if !seen.insert(r.lot.coin.as_str()) {
                continue;
            }
            let x = r.seen.values.get(m);
            text.push_str(&format!(
                "{} sd={} grid={} send={} value={:.6} latest_source={} | {}\n",
                r.lot.coin,
                r.lot.sd,
                r.lot.phase,
                r.send,
                r.v(m).unwrap_or(f64::NAN),
                x.map_or(0, |x| x.seen),
                x.map_or("", |x| x.how.as_str()),
            ));
        }
    }
    text
}

pub(super) fn write(args: &Args, rows: &[Row], ctx: &Ctx) -> Result<()> {
    for t in [
        marks(rows),
        blind(rows),
        cross(rows),
        halves(rows),
        borders(rows),
        behind(rows),
        return_on_blows(ctx),
        agree(rows),
        case(rows, ctx),
    ] {
        t.write(&args.out)?;
    }
    std::fs::write(args.out.join("passport-hand.txt"), by_hand(rows))?;
    Ok(())
}
