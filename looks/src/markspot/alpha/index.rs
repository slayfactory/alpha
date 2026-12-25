//! Is the index's Alpha part Alpha's last trade? The vendor's index-part rows of three days against the trades. The row's own stamp (`data.time`, the
//! exchange's REST answer) is the moment compared, not the moment the vendor received it. Lags `L`: the trade at `data.time - L`.

use super::came::raw;
use super::net::FREE_DAYS;
use super::{parts, ALPHA};
use crate::markspot::{Args, DAY_MS};
use anyhow::{Context, Result};
use std::collections::BTreeMap;

const LAGS: [i64; 29] = [
    -10_000, -5_000, -3_000, -2_000, -1_000, -500, 0, 250, 500, 750, 1_000, 1_250, 1_500, 1_750,
    2_000, 2_500, 3_000, 4_000, 5_000, 7_000, 10_000, 15_000, 20_000, 25_000, 30_000, 35_000,
    40_000, 50_000, 60_000,
];
const NAMES: [&str; 11] = [
    "last trade",
    "the trade before the last",
    "time mean of the last 1 s",
    "time mean 5 s",
    "time mean 10 s",
    "time mean 30 s",
    "time mean 60 s",
    "volume mean of the trades of the last 1 s (none: last)",
    "volume mean 5 s",
    "volume mean 10 s",
    "volume mean 60 s",
];
const TIME_MEANS: [i64; 5] = [1_000, 5_000, 10_000, 30_000, 60_000];
const VOL_MEANS: [i64; 4] = [1_000, 5_000, 10_000, 60_000];

/// One row of the vendor: the Alpha part of a coin's index.
struct Row {
    coin: String,
    day: usize,
    /// the exchange's stamp of the answer
    t: i64,
    /// the vendor's receive time less the stamp
    late: i64,
    price: f64,
    weight: f64,
}

/// (rows of the coin seen, rows with an Alpha part) and the rows with a part.
type Seen = BTreeMap<(String, usize), (usize, usize)>;

fn rows(a: &Args) -> Result<(Vec<Row>, Seen)> {
    let mut out = Vec::new();
    let mut seen: Seen = Default::default();
    for (d, &day) in FREE_DAYS.iter().enumerate() {
        let date = chrono::DateTime::from_timestamp_millis(day)
            .context("day")?
            .format("%Y-%m-%d")
            .to_string();
        let path = a.work.join(format!("tardis-{date}.zst"));
        let text = zstd::stream::decode_all(
            std::fs::File::open(&path).with_context(|| path.display().to_string())?,
        )?;
        for line in String::from_utf8(text)?.lines() {
            let Some((local, json)) = line.split_once(' ') else {
                continue;
            };
            let j: serde_json::Value = serde_json::from_str(json).context("row")?;
            let data = &j["data"];
            let (Some(coin), Some(t), Some(list)) = (
                data["symbol"].as_str(),
                data["time"].as_i64(),
                data["constituents"].as_array(),
            ) else {
                continue;
            };
            let got = chrono::DateTime::parse_from_rfc3339(local)
                .context("local stamp")?
                .timestamp_millis();
            let total: f64 = list
                .iter()
                .filter_map(|c| c["weight"].as_str()?.parse::<f64>().ok())
                .sum();
            let e = seen.entry((coin.to_string(), d)).or_default();
            e.0 += 1;
            for c in list.iter().filter(|c| c["exchange"] == ALPHA) {
                e.1 += 1;
                out.push(Row {
                    coin: coin.to_string(),
                    day: d,
                    t,
                    late: got - t,
                    price: c["price"].as_str().context("price")?.parse()?,
                    weight: c["weight"].as_str().context("weight")?.parse::<f64>()? / total,
                });
            }
        }
    }
    out.sort_by(|a, b| a.coin.cmp(&b.coin).then(a.t.cmp(&b.t)));
    Ok((out, seen))
}

/// The candidates at `t` from the trades: (last, before, time means, volume means), and the age of the last trade.
fn candidates(tr: &[(i64, i64, f64, f64)], t: i64) -> Option<([f64; 11], i64)> {
    let k = tr.partition_point(|x| x.1 <= t);
    let last = tr[..k].last()?;
    let mut v = [f64::NAN; 11];
    v[0] = last.2;
    if k >= 2 {
        v[1] = tr[k - 2].2;
    }
    for (n, &ms) in TIME_MEANS.iter().enumerate() {
        let from = t - ms;
        let mut j = tr.partition_point(|x| x.1 <= from);
        let mut px = if j > 0 { tr[j - 1].2 } else { tr[0].2 };
        let (mut at, mut sum) = (from, 0.0);
        while j < k {
            sum += px * (tr[j].1 - at) as f64;
            at = tr[j].1;
            px = tr[j].2;
            j += 1;
        }
        v[2 + n] = (sum + px * (t - at) as f64) / ms as f64;
    }
    for (n, &ms) in VOL_MEANS.iter().enumerate() {
        let j = tr.partition_point(|x| x.1 <= t - ms);
        let (s, q) = tr[j..k]
            .iter()
            .fold((0.0, 0.0), |a, x| (a.0 + x.2 * x.3, a.1 + x.3));
        v[7 + n] = if q > 0.0 { s / q } else { last.2 };
    }
    Some((v, t - last.1))
}

const BINS: usize = 160;

/// A cell of equality: minutes, equal to 1e-7, within 0.01 %, within 0.1 %, errors in %.
#[derive(Default, Clone)]
struct Eq {
    n: usize,
    exact: usize,
    near: usize,
    wide: usize,
    /// bins of 1/20 of a decade from 1e-5 %
    err: Vec<u32>,
}

impl Eq {
    fn add(&mut self, ours: f64, theirs: f64) {
        if !ours.is_finite() {
            return;
        }
        let e = (ours / theirs - 1.0).abs();
        self.n += 1;
        self.exact += usize::from(e < 1e-7);
        self.near += usize::from(e < 1e-4);
        self.wide += usize::from(e < 1e-3);
        if self.err.is_empty() {
            self.err = vec![0; BINS];
        }
        let b = (((e * 100.0).max(1e-5).log10() + 5.0) * 20.0) as usize;
        self.err[b.min(BINS - 1)] += 1;
    }

    /// The error at the share `p` of the minutes, % (the middle of its bin).
    fn q(&self, p: f64) -> f64 {
        let want = (self.n.saturating_sub(1) as f64 * p) as u64;
        let mut seen = 0;
        for (k, &c) in self.err.iter().enumerate() {
            seen += u64::from(c);
            if seen > want {
                return 10f64.powf((k as f64 + 0.5) / 20.0 - 5.0);
            }
        }
        f64::NAN
    }

    fn line(&self) -> String {
        let p = |a: usize| 100.0 * a as f64 / self.n.max(1) as f64;
        format!(
            "{}\t{:.1}\t{:.1}\t{:.1}\t{:.4}\t{:.4}",
            self.n,
            p(self.exact),
            p(self.near),
            p(self.wide),
            self.q(0.5),
            self.q(0.9)
        )
    }
}

const HEAD: &str = "minutes\tequal (1e-7) of 100\twithin 0.01 %\twithin 0.1 %\terror % p50\tp90";

pub fn run(a: &Args) -> Result<()> {
    let coins = parts(a)?;
    let (rows, seen) = rows(a)?;
    // [name][lag]
    let mut eq = vec![Eq::default(); NAMES.len() * LAGS.len()];
    let mut cur: (String, Vec<(i64, i64, f64, f64)>) = Default::default();
    let mut no_trade = 0usize;
    for r in &rows {
        let Some(part) = coins.get(&r.coin) else {
            continue;
        };
        if cur.0 != r.coin {
            cur = (r.coin.clone(), raw(a, &part.vsym));
        }
        // the unit of the part: the trade x its multiple
        let ours = r.price / part.mult;
        if candidates(&cur.1, r.t).is_none() {
            no_trade += 1;
            continue;
        }
        for (l, &lag) in LAGS.iter().enumerate() {
            if let Some((v, _)) = candidates(&cur.1, r.t - lag) {
                for (m, x) in v.iter().enumerate() {
                    eq[m * LAGS.len() + l].add(*x, ours);
                }
            }
        }
    }
    let mut table = format!("form\tL ms\t{HEAD}\n");
    let mut s = String::new();
    let mut late: Vec<i64> = rows.iter().map(|r| r.late).collect();
    late.sort_unstable();
    let q = |p: f64| {
        late.get(((late.len().max(1) - 1) as f64 * p) as usize)
            .copied()
            .unwrap_or(0)
    };
    s.push_str(&format!(
        "rows with an Alpha part {}, without a trade before them {no_trade}; vendor's receive time less the row's own stamp, ms: p10 {} / p50 {} / p90 {}\n",
        rows.len(),
        q(0.1),
        q(0.5),
        q(0.9)
    ));
    s.push_str(&format!(
        "form\tbest L ms (most equal, then least error)\t{HEAD}\n"
    ));
    let mut best = (0usize, 0usize, 0.0f64);
    for (m, name) in NAMES.iter().enumerate() {
        // (lag, share of minutes equal, median error)
        let mut top = (0usize, -1.0f64, f64::MAX);
        for (l, lag) in LAGS.iter().enumerate() {
            let c = &eq[m * LAGS.len() + l];
            table.push_str(&format!("{name}\t{lag}\t{}\n", c.line()));
            let share = c.exact as f64 / c.n.max(1) as f64;
            let err = c.q(0.5);
            if share.total_cmp(&top.1).then(top.2.total_cmp(&err)).is_gt() {
                top = (l, share, err);
            }
        }
        let c = &eq[m * LAGS.len() + top.0];
        s.push_str(&format!("{name}\t{}\t{}\n", LAGS[top.0], c.line()));
        if top.1 > best.2 {
            best = (m, top.0, top.1);
        }
    }
    std::fs::create_dir_all(super::dir(a))?;
    std::fs::write(super::dir(a).join("index-lags.tsv"), table)?;

    // the best form by the age of the last trade, on moving minutes, by day
    let (m, l) = (best.0, best.1);
    s.push_str(&format!(
        "best: {} at L = {} ms\ncut\t{HEAD}\tmean weight of the part\n",
        NAMES[m], LAGS[l]
    ));
    let mut cuts: BTreeMap<String, (Eq, f64)> = Default::default();
    let mut prev: (String, i64, f64) = Default::default();
    let mut cur: (String, Vec<(i64, i64, f64, f64)>) = Default::default();
    for r in &rows {
        let Some(part) = coins.get(&r.coin) else {
            continue;
        };
        if cur.0 != r.coin {
            cur = (r.coin.clone(), raw(a, &part.vsym));
        }
        let moved =
            prev.0 == r.coin && r.t - prev.1 < 150_000 && (r.price / prev.2 - 1.0).abs() >= 0.003;
        prev = (r.coin.clone(), r.t, r.price);
        let Some((v, age)) = candidates(&cur.1, r.t - LAGS[l]) else {
            continue;
        };
        let age_name = match age {
            ..=1_000 => "last trade 0 - 1 s old",
            1_001..=10_000 => "last trade 1 - 10 s old",
            10_001..=60_000 => "last trade 10 - 60 s old",
            60_001..=600_000 => "last trade 1 - 10 min old",
            _ => "last trade over 10 min old",
        };
        let mut names = vec![
            age_name.to_string(),
            format!("day {}", ["1 October", "1 November", "1 December"][r.day]),
            format!("quote {}", part.quote),
        ];
        if moved {
            names.push("the part moved 0.3 % and more since the row 2 minutes before".into());
        }
        for n in names {
            let c = cuts.entry(n).or_default();
            c.0.add(v[m], r.price / part.mult);
            c.1 += r.weight;
        }
    }
    for (n, (c, w)) in &cuts {
        s.push_str(&format!(
            "{n}\t{}\t{:.3}\n",
            c.line(),
            w / c.n.max(1) as f64
        ));
    }

    // weights of those days against today's
    let mut by: BTreeMap<(String, usize), (f64, usize)> = Default::default();
    for r in &rows {
        let e = by.entry((r.coin.clone(), r.day)).or_default();
        e.0 += r.weight;
        e.1 += 1;
    }
    let mut weights = String::from(
        "coin\tday\trows\trows with an Alpha part\tmean weight that day\tweight today\n",
    );
    s.push_str("day\tcoins with rows\twith an Alpha part that day\tweight that day, mean\ttoday's, same coins\t|difference| p50\tp90\n");
    for (d, day) in FREE_DAYS.iter().enumerate() {
        let (mut had, mut with) = (0usize, Vec::new());
        for part in coins.values() {
            let Some(&(n, k)) = seen.get(&(part.coin.clone(), d)) else {
                continue;
            };
            had += 1;
            let w = by
                .get(&(part.coin.clone(), d))
                .map_or(0.0, |x| x.0 / x.1 as f64);
            if k > 0 {
                with.push((w, part.weight));
            }
            weights.push_str(&format!(
                "{}\t{}\t{n}\t{k}\t{w:.4}\t{:.4}\n",
                part.coin,
                day / DAY_MS,
                part.weight
            ));
        }
        let mut diff: Vec<f64> = with.iter().map(|x| (x.0 - x.1).abs()).collect();
        diff.sort_by(f64::total_cmp);
        let q = |p: f64| {
            diff.get(((diff.len().max(1) - 1) as f64 * p) as usize)
                .copied()
                .unwrap_or(f64::NAN)
        };
        let mean = |k: usize| {
            with.iter()
                .map(|x| if k == 0 { x.0 } else { x.1 })
                .sum::<f64>()
                / with.len().max(1) as f64
        };
        s.push_str(&format!(
            "{}\t{had}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\n",
            ["1 October", "1 November", "1 December"][d],
            with.len(),
            mean(0),
            mean(1),
            q(0.5),
            q(0.9)
        ));
    }
    std::fs::write(super::dir(a).join("index-weights.tsv"), weights)?;
    super::write(a, "index.txt", &s)
}
