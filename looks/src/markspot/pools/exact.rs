//! The exact check: the price after the last swap at the row's stamp less L, and its time means and means of pools, against the part. The word is
//! read by the rule of `chain-pools.md`, written before any price.

use super::data::{last, mean, swaps, ticker, Series};
use super::{rows, write, Cell, Kind, Pool, Row, EQUAL, HEAD, USDT, WBNB};
use crate::markspot::alpha::net::FREE_DAYS;
use crate::markspot::Args;
use anyhow::{Context, Result};
use std::collections::BTreeMap;

const HAJIMI: &str = "0x82ec31d69b3c289e541b50e30681fd1acad24444";
const CLO: &str = "0x81d3a238b02827f62b9f390f947d36d4a5bf89d2";
const ON: &str = "0x0e4f6209ed984b21edea43ace6e09559ed051d48";
const SIREN: &str = "0x997a58129890bbda032231a52ed1ddc845fc18e1";
const Q: &str = "0xc07e1300dc138601fa6b0b59f8d0fa477e690589";

const fn p(
    coin: &'static str,
    name: &'static str,
    id: &'static str,
    kind: Kind,
    token: &'static str,
    quote: &'static str,
    bnb: bool,
) -> Pool {
    Pool {
        coin,
        name,
        id,
        kind,
        token,
        quote,
        bnb,
    }
}

/// A coin's pools, the dominant first, then by the public list's liquidity.
const POOLS: [Pool; 9] = [
    p(
        "哈基米",
        "PancakeSwap v2 / WBNB",
        "0xc33bacff9141da689875e6381c1932348ab4c5cb",
        Kind::V2,
        HAJIMI,
        WBNB,
        true,
    ),
    p(
        "哈基米",
        "PancakeSwap v3 1% / USDT",
        "0x31d3f4016ff42be89468868ba3ee3f6d70ac6f49",
        Kind::V3,
        HAJIMI,
        USDT,
        false,
    ),
    p(
        "哈基米",
        "Uniswap v3 1% / USDT",
        "0x3a97f913c1b534612374d3bcb7b71c7735e43d3f",
        Kind::V3,
        HAJIMI,
        USDT,
        false,
    ),
    p(
        "CLO",
        "PancakeSwap Infinity 0.007% / USDT",
        "0x8d23f1230c18b8a6e2c7fd5f74fb5b11e3c023018438328022278fd8cd015263",
        Kind::Infinity,
        CLO,
        USDT,
        false,
    ),
    p(
        "CLO",
        "PancakeSwap v3 1% / USDT",
        "0xea4d99d5fbbb904ee980c86ee2d376c36cfa0434",
        Kind::V3,
        CLO,
        USDT,
        false,
    ),
    p(
        "CLO",
        "Uniswap v3 1% / USDT",
        "0xc8f33096e3f27f7841cbf28ed87670a56c01b31f",
        Kind::V3,
        CLO,
        USDT,
        false,
    ),
    p(
        "ON",
        "PancakeSwap v3 0.01% / USDT",
        "0x4620f5c127a6055fbebb1f71327d60ff079c9060",
        Kind::V3,
        ON,
        USDT,
        false,
    ),
    p(
        "SIREN",
        "PancakeSwap v3 1% / WBNB",
        "0xb2af49dbf526054faf19602860a5e298a79f3d05",
        Kind::V3,
        SIREN,
        WBNB,
        true,
    ),
    p(
        "Q",
        "PancakeSwap v3 0.01% / USDT",
        "0x8bafe0bdd3eb9ae0539f5b32e771c1a72a189b7f",
        Kind::V3,
        Q,
        USDT,
        false,
    ),
];

/// (name in the tables, coin, compared with the pool part, counted in the word)
const TARGETS: [(&str, &str, bool, bool); 6] = [
    ("哈基米", "哈基米", false, true),
    ("CLO", "CLO", false, true),
    ("ON", "ON", false, true),
    ("control: SIREN pancakeswapV3 part", "SIREN", true, false),
    ("control: Q pancakeswapV3 part", "Q", true, false),
    ("beside: SIREN Alpha part", "SIREN", false, false),
];

const FORMS: [&str; 6] = [
    "last swap",
    "time mean 10 s",
    "time mean 30 s",
    "time mean 60 s",
    "mean of the 2 largest pools",
    "mean of the 3 largest pools",
];
/// The BNB index at the stamp less this many seconds; `SAME` = at the pool's own L.
const BNB_LAGS: [i64; 9] = [SAME, 0, 1, 2, 3, 5, 10, 15, 30];
const SAME: i64 = -1;
/// A swap this long before the day still counts (the download starts there).
const BEFORE_MS: i64 = 900_000;

fn lags() -> Vec<i64> {
    (0..=30).chain((35..=120).step_by(5)).collect()
}

/// The pools of a coin with their series, and Binance's BNB index.
struct Coin<'a> {
    pools: Vec<(&'a Pool, &'a Series)>,
    bnb: &'a Series,
}

impl Coin<'_> {
    /// A form's price in USD at `t - l` seconds.
    fn price(&self, form: usize, t: i64, l: i64, bl: i64, day: i64) -> Option<f64> {
        let at = t - l * 1000;
        let usd = |pool: &Pool, q: f64| -> Option<f64> {
            if pool.bnb {
                let b = if bl == SAME { l } else { bl };
                Some(q * last(self.bnb, t - b * 1000)?.1)
            } else {
                Some(q)
            }
        };
        let one = |k: usize| -> Option<f64> {
            let (pool, s) = *self.pools.get(k)?;
            let (ms, q) = last(s, at)?;
            // a second and third pool may sleep for days: only the dominant one must have traded that day
            if k == 0 && ms < day - BEFORE_MS {
                return None;
            }
            usd(pool, q)
        };
        match form {
            0 => one(0),
            1..=3 => {
                let (pool, s) = *self.pools.first()?;
                let w = [10_000, 30_000, 60_000][form - 1];
                usd(pool, mean(s, at, w)?)
            }
            4 => Some((one(0)? + one(1)?) / 2.0),
            _ => Some((one(0)? + one(1)? + one(2)?) / 3.0),
        }
    }
}

/// (form, L) -> per counted coin: (name, share equal at its best BNB lag, least median at its best BNB lag).
type Common = BTreeMap<(usize, i64), Vec<(&'static str, f64, f64)>>;
/// (form, L, BNB lag) -> the differences.
type Cells = BTreeMap<(usize, i64, i64), Cell>;

fn cells(c: &Coin, list: &[(&Row, f64)]) -> Cells {
    let bnb = c.pools.iter().any(|x| x.0.bnb);
    let mut out = Cells::new();
    for form in 0..FORMS.len() {
        if (form == 4 && c.pools.len() < 2) || (form == 5 && c.pools.len() < 3) {
            continue;
        }
        for &l in &lags() {
            for &bl in &BNB_LAGS {
                if !bnb && bl != SAME {
                    continue;
                }
                let mut cell = Cell::default();
                for (r, want) in list {
                    if let Some(x) = c.price(form, r.t, l, bl, FREE_DAYS[r.day]) {
                        cell.add(x, *want);
                    }
                }
                out.insert((form, l, bl), cell);
            }
        }
    }
    out
}

/// Most rows equal, then the least median.
fn best<'a>(
    it: impl Iterator<Item = (&'a (usize, i64, i64), &'a Cell)>,
) -> Option<((usize, i64, i64), &'a Cell)> {
    it.map(|(k, c)| (*k, c, c.under(EQUAL), c.q(0.5)))
        .max_by(|a, b| a.2.total_cmp(&b.2).then(b.3.total_cmp(&a.3)))
        .map(|(k, c, _, _)| (k, c))
}

fn lag_name(bl: i64) -> String {
    if bl == SAME {
        "as L".into()
    } else {
        format!("{bl}")
    }
}

/// The level, the age of the last swap, the days and the steps without a swap, at the lag of the least median of the last swap.
fn attack(name: &str, c: &Coin, list: &[(&Row, f64)], l: i64, bl: i64) -> String {
    let mut s = String::new();
    let Some(&(_, main)) = c.pools.first() else {
        return s;
    };
    let mut signed = Vec::new();
    let mut ages: BTreeMap<&str, Cell> = Default::default();
    let mut days: [Cell; 3] = Default::default();
    // (steps with no swap, of them the part moved), (all steps, moved)
    let (mut quiet, mut all) = ((0usize, 0usize), (0usize, 0usize));
    let mut prev: Option<(i64, usize, f64)> = None;
    for (r, want) in list {
        let at = r.t - l * 1000;
        if let (Some(x), Some((ms, _))) = (c.price(0, r.t, l, bl, FREE_DAYS[r.day]), last(main, at))
        {
            signed.push(want / x - 1.0);
            let age = match at - ms {
                ..=3_000 => "last swap 0 - 3 s old",
                3_001..=60_000 => "last swap 3 - 60 s old",
                _ => "last swap over 60 s old",
            };
            ages.entry(age).or_default().add(x, *want);
            if let Some(d) = days.get_mut(r.day) {
                d.add(x, *want);
            }
        }
        if let Some((t, _, was)) = prev.filter(|p| p.1 == r.day && r.t - p.0 < 150_000) {
            let moved = usize::from((want / was - 1.0).abs() > EQUAL);
            all = (all.0 + 1, all.1 + moved);
            // no swap in the step nor in the two minutes before it
            if last(main, at).is_none_or(|x| x.0 <= t - l * 1000 - 120_000) {
                quiet = (quiet.0 + 1, quiet.1 + moved);
            }
        }
        prev = Some((r.t, r.day, *want));
    }
    signed.sort_by(f64::total_cmp);
    let q = |p: f64| {
        signed
            .get((signed.len().saturating_sub(1) as f64 * p) as usize)
            .map_or(f64::NAN, |x| x * 100.0)
    };
    s.push_str(&format!(
        "{name}\tpart over pool less 1, % p10 / p50 / p90\t{:.4} / {:.4} / {:.4}\n",
        q(0.1),
        q(0.5),
        q(0.9)
    ));
    for (age, cell) in &ages {
        s.push_str(&format!("{name}\t{age}\t{}\n", cell.line()));
    }
    for (d, cell) in days.iter().enumerate() {
        let day = FREE_DAYS[d];
        let n = main
            .iter()
            .filter(|x| x.0 >= day && x.0 < day + crate::markspot::DAY_MS)
            .count();
        s.push_str(&format!(
            "{name}\tday {}, swaps in the dominant pool {n}\t{}\n",
            ["1 October", "1 November", "1 December"][d],
            cell.line()
        ));
    }
    s.push_str(&format!(
        "{name}\tsteps of 2 minutes with no swap in them nor 2 minutes before: {}, the part moved in {:.1} of 100 (all steps: {}, {:.1})\n",
        quiet.0,
        100.0 * quiet.1 as f64 / quiet.0.max(1) as f64,
        all.0,
        100.0 * all.1 as f64 / all.0.max(1) as f64
    ));
    s
}

/// The Alpha part against what else we hold, by the same rule: the other parts of its own row and the mark.
fn others(a: &Args, coin: &str, list: &[(&Row, f64)]) -> Result<String> {
    let mark = ticker(&a.dex, &format!("marktick-{coin}-"), "mark_price")?;
    let mut s = String::new();
    type Get = fn(&Row) -> Option<f64>;
    let parts: [(&str, Get); 3] = [
        ("our futures' part of the row", |r| r.fut),
        ("Gate's part of the row", |r| r.gate),
        ("MEXC's part of the row", |r| r.mexc),
    ];
    for (name, get) in parts {
        let mut c = Cell::default();
        for (r, want) in list {
            if let Some(x) = get(r) {
                c.add(x, *want);
            }
        }
        if c.n() > 0 {
            s.push_str(&format!("{coin}\t{name}\t{}\n", c.line()));
        }
    }
    let mut c = Cell::default();
    for (r, want) in list {
        if let Some((_, x)) = last(&mark, r.t) {
            c.add(x, *want);
        }
    }
    s.push_str(&format!("{coin}\tthe mark at the stamp\t{}\n", c.line()));
    Ok(s)
}

pub fn run(a: &Args) -> Result<()> {
    let coins: Vec<&str> = TARGETS.iter().map(|x| x.1).collect();
    let all = rows(a, &coins)?;
    let series = swaps(&a.dex, &POOLS)?;
    let bnb = ticker(&a.dex, "bnbtick-", "index_price")?;
    let mut table = format!("what\tform\tL s\tBNB L s\t{HEAD}\n");
    let mut s = String::from("pool\tevents\n");
    for (pool, x) in POOLS.iter().zip(&series) {
        s.push_str(&format!(
            "{} {} {}\t{}\n",
            pool.coin,
            pool.name,
            pool.id,
            x.len()
        ));
    }
    s.push_str(&format!("\nwhat\tform, best L, BNB L\t{HEAD}\n"));
    let mut att = String::from("\n");
    let mut other = format!("\nAlpha part against\twhat\t{HEAD}\n");
    let mut common = Common::new();
    for (name, coin, dex, counted) in TARGETS {
        let c = Coin {
            pools: POOLS
                .iter()
                .zip(&series)
                .filter(|x| x.0.coin == coin)
                .collect(),
            bnb: &bnb,
        };
        let list: Vec<(&Row, f64)> = all
            .get(coin)
            .with_context(|| format!("no rows of {coin}"))?
            .iter()
            .filter_map(|r| Some((r, if dex { r.dex? } else { r.alpha? })))
            .collect();
        let got = cells(&c, &list);
        for (&(form, l, bl), cell) in &got {
            table.push_str(&format!(
                "{name}\t{}\t{l}\t{}\t{}\n",
                FORMS[form],
                lag_name(bl),
                cell.line()
            ));
        }
        for (form, form_name) in FORMS.iter().enumerate() {
            if let Some(((_, l, bl), cell)) = best(got.iter().filter(|x| x.0 .0 == form)) {
                s.push_str(&format!(
                    "{name}\t{form_name}, L {l}, BNB {}\t{}\n",
                    lag_name(bl),
                    cell.line()
                ));
            }
        }
        // the least median of the last swap
        let near = got
            .iter()
            .filter(|x| x.0 .0 == 0)
            .min_by(|a, b| a.1.q(0.5).total_cmp(&b.1.q(0.5)))
            .context("no cell")?;
        let ((_, l, bl), cell) = (*near.0, near.1);
        s.push_str(&format!(
            "{name}\tleast median: last swap, L {l}, BNB {}\t{}\n",
            lag_name(bl),
            cell.line()
        ));
        att.push_str(&attack(name, &c, &list, l, bl));
        if counted {
            other.push_str(&others(a, coin, &list)?);
            let mut by: BTreeMap<(usize, i64), (f64, f64)> = Default::default();
            for (&(form, l, _), cell) in &got {
                let e = by.entry((form, l)).or_insert((0.0, f64::MAX));
                e.0 = e.0.max(cell.under(EQUAL));
                e.1 = e.1.min(cell.q(0.5));
            }
            for (k, v) in by {
                common.entry(k).or_default().push((coin, v.0, v.1));
            }
        }
    }
    // the second best coin is what «two of three» reads
    let second = |v: &[(&str, f64, f64)], k: usize, up: bool| {
        let mut x: Vec<f64> = v.iter().map(|c| if k == 0 { c.1 } else { c.2 }).collect();
        x.sort_by(f64::total_cmp);
        if up {
            x.reverse();
        }
        x.get(1).copied()
    };
    let by_equal = common
        .iter()
        .filter_map(|(k, v)| Some((k, v, second(v, 0, true)?)))
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .context("no common lag")?;
    let by_median = common
        .iter()
        .filter_map(|(k, v)| Some((k, v, second(v, 1, false)?)))
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .context("no common lag")?;
    let word = if by_equal.2 >= 50.0 {
        "the part is the pool"
    } else if by_median.2 <= 0.05 {
        "near"
    } else {
        "no"
    };
    s.push_str(&format!(
        "\nat one lag common to all, the second best coin's share equal is at most {:.1} of 100 ({}, L {}): {}\n",
        by_equal.2,
        FORMS[by_equal.0 .0],
        by_equal.0 .1,
        by_equal.1.iter().map(|c| format!("{} {:.1}", c.0, c.1)).collect::<Vec<_>>().join(", ")
    ));
    s.push_str(&format!(
        "at one lag common to all, the second best coin's median is at least {:.4} % ({}, L {}): {}\nWORD: {word}\n",
        by_median.2,
        FORMS[by_median.0 .0],
        by_median.0 .1,
        by_median.1.iter().map(|c| format!("{} {:.4}", c.0, c.2)).collect::<Vec<_>>().join(", ")
    ));
    s.push_str(&att);
    s.push_str(&other);
    write(a, "exact.tsv", &table)?;
    write(a, "exact.txt", &s)?;
    print!("{s}");
    Ok(())
}
