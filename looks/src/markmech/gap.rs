//! M2, the second reading: how much of a small move of our futures passes into the index, by how far the futures stand from the other sources. A jump of the futures is mostly a move of the whole
//! market (the coins without our futures in the index follow it too), so the rule is looked for in the response to small moves at a standing gap. With today's weight `w`, the other sources are
//! `(index - w x futures) / (1 - w)` and the gap is futures / others - 1; under the rule of 5 % the response is `w` more inside the gap than outside it, and nothing changes for `w = 0`.

use super::data::Coin;
use super::stats::{quantile, slot, val, Boot};
use anyhow::Result;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// The futures' price of the row is taken this much before the stamp (`data::OFF[3]` = 950 ms: the lag that foretells best).
const LAG: usize = 3;
const EDGES: [f64; 11] = [1.0, 2.0, 3.0, 4.0, 4.5, 5.0, 5.5, 6.0, 8.0, 12.0, 1e9];
const NAMES: [&str; 11] = [
    "0-1", "1-2", "2-3", "3-4", "4-4.5", "4.5-5", "5-5.5", "5.5-6", "6-8", "8-12", "12+",
];

/// The same on the axis with no weight in it, gap = futures / index - 1: a coin of weight 0.25 and more, three rows apart.
const RAW_EDGES: [f64; 11] = [1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.0, 8.0, 1e9];
const RAW_NAMES: [&str; 11] = [
    "0-1", "1-1.5", "1.5-2", "2-2.5", "2.5-3", "3-3.5", "3.5-4", "4-5", "5-6", "6-8", "8+",
];

/// (weights, rows apart, gap bin, side of the gap, a gap of 5 % and more in the last 60 rows)
type Key = (&'static str, usize, usize, bool, bool);

#[derive(Default, Clone, Copy)]
struct Sum {
    n: u64,
    xx: f64,
    xy: f64,
}

#[derive(Default)]
pub struct Acc {
    days: BTreeMap<Key, Vec<Sum>>,
    /// three rows apart, coin -> (weight, [gap under 2 %, gap 5 % and more])
    coins: BTreeMap<String, (f64, [Sum; 2])>,
    /// (coin, bin of `RAW_EDGES`, day) on the axis futures / index
    raw: BTreeMap<(String, usize, i64), Sum>,
}

impl Acc {
    pub fn coin(&mut self, c: &Coin) {
        let Some(w) = c.w.filter(|w| *w < 0.95) else {
            return;
        };
        let group = c.group();
        let n = c.t.len();
        // the gap to the other sources as it stands at row j, known from that row
        let gap = |j: usize| -> Option<f64> {
            let f = c.fut(LAG, j);
            let others = c.index(j) - w * f;
            (f > 0.0 && others > 0.0).then(|| (f * (1.0 - w) / others - 1.0) * 100.0)
        };
        for k in [1usize, 3] {
            let mut day: BTreeMap<Key, Sum> = BTreeMap::new();
            let mut at = val(&c.t, 0) / 86_400_000;
            let mut far: Option<usize> = None;
            for j in k..n {
                let d = val(&c.t, j) / 86_400_000;
                if d != at {
                    for (key, v) in std::mem::take(&mut day) {
                        self.days.entry(key).or_default().push(v);
                    }
                    at = d;
                }
                let b = j - k;
                let Some(g) = gap(b) else { continue };
                if g.abs() >= 5.0 {
                    far = Some(b);
                }
                if usize::try_from(val(&c.run, j)).unwrap_or(0) < k
                    || j % k != 0
                    || val(&c.f[LAG], j) <= 0
                {
                    continue;
                }
                let x = (c.fut(LAG, j) / c.fut(LAG, b) - 1.0) * 100.0;
                if !(0.05..1.0).contains(&x.abs()) {
                    continue;
                }
                let y = (c.index(j) / c.index(b) - 1.0) * 100.0;
                if k == 3 && w >= 0.25 {
                    let r = (c.fut(LAG, b) / c.index(b) - 1.0).abs() * 100.0;
                    let bin = RAW_EDGES
                        .iter()
                        .position(|e| r < *e)
                        .unwrap_or(RAW_EDGES.len() - 1);
                    let e = self.raw.entry((c.name.clone(), bin, d)).or_default();
                    e.n += 1;
                    e.xx += x * x;
                    e.xy += x * y;
                }
                let bin = EDGES
                    .iter()
                    .position(|e| g.abs() < *e)
                    .unwrap_or(EDGES.len() - 1);
                let after = g.abs() < 5.0 && far.is_some_and(|f| b - f <= 60);
                let e = day.entry((group, k, bin, g > 0.0, after)).or_default();
                e.n += 1;
                e.xx += x * x;
                e.xy += x * y;
                let side = if g.abs() < 2.0 {
                    Some(0)
                } else if g.abs() >= 5.0 {
                    Some(1)
                } else {
                    None
                };
                if let Some(side) = side.filter(|_| k == 3) {
                    let both = &mut self
                        .coins
                        .entry(c.name.clone())
                        .or_insert((w, Default::default()))
                        .1;
                    let e = slot(both, side);
                    e.n += 1;
                    e.xx += x * x;
                    e.xy += x * y;
                }
            }
            for (key, v) in day {
                self.days.entry(key).or_default().push(v);
            }
        }
    }

    pub fn merge(&mut self, o: Acc) {
        for (k, v) in o.days {
            self.days.entry(k).or_default().extend(v);
        }
        self.coins.extend(o.coins);
        self.raw.extend(o.raw);
    }

    pub fn write(&mut self, out: &Path) -> Result<()> {
        // the sides and the "after 5+" rows are also summed together
        let mut table: BTreeMap<(&str, usize, &str, usize), Vec<Sum>> = BTreeMap::new();
        for (&(group, k, bin, up, after), v) in &self.days {
            let side = if up { "futures above" } else { "futures below" };
            for cut in ["both sides", side] {
                table
                    .entry((group, k, cut, bin))
                    .or_default()
                    .extend_from_slice(v);
            }
            if bin < 6 {
                table
                    .entry((
                        group,
                        k,
                        if after {
                            "after a gap of 5+ in the last 60 rows"
                        } else {
                            "no gap of 5+ before"
                        },
                        bin,
                    ))
                    .or_default()
                    .extend_from_slice(v);
            }
        }
        let mut s = String::from(
            "weights\trows_apart\tcut\tgap_pct\tn\tcoin_days\tpasses_into_index\tlo\thi\n",
        );
        for ((group, k, cut, bin), mut v) in table {
            v.sort_by(|a, b| a.xx.total_cmp(&b.xx).then(a.xy.total_cmp(&b.xy)));
            let (mut n, mut xx, mut xy) = (0, 0.0, 0.0);
            for x in &v {
                n += x.n;
                xx += x.xx;
                xy += x.xy;
            }
            let mut boot = Boot::new();
            let mut draws: Vec<f64> = (0..300)
                .map(|_| {
                    let (mut a, mut b) = (0.0, 0.0);
                    for _ in 0..v.len() {
                        let x = val(&v, boot.below(v.len()));
                        a += x.xy;
                        b += x.xx;
                    }
                    a / b
                })
                .collect();
            let _ = writeln!(
                s,
                "{group}\t{k}\t{cut}\t{}\t{n}\t{}\t{:.3}\t{:.3}\t{:.3}",
                val(&NAMES, bin),
                v.len(),
                xy / xx,
                quantile(&mut draws, 0.025),
                quantile(&mut draws, 0.975)
            );
        }
        std::fs::write(out.join("m2-gap.tsv"), s)?;
        let mut s =
            String::from("sym\tweight\tn_gap_under_2\tpasses_under_2\tn_gap_5_up\tpasses_5_up\n");
        for (sym, (w, [a, b])) in &self.coins {
            let _ = writeln!(
                s,
                "{sym}\t{w}\t{}\t{:.3}\t{}\t{:.3}",
                a.n,
                a.xy / a.xx,
                b.n,
                b.xy / b.xx
            );
        }
        std::fs::write(out.join("m2-gap-coins.tsv"), s)?;
        let mut by: BTreeMap<(&str, usize), Vec<Sum>> = BTreeMap::new();
        for ((sym, bin, _), v) in &self.raw {
            by.entry((sym, *bin)).or_default().push(*v);
        }
        let mut s =
            String::from("sym\tgap_futures_index_pct\tn\tdays\tpasses_into_index\tlo\thi\n");
        for ((sym, bin), v) in by {
            let (mut n, mut xx, mut xy) = (0, 0.0, 0.0);
            for x in &v {
                n += x.n;
                xx += x.xx;
                xy += x.xy;
            }
            let mut boot = Boot::new();
            let mut draws: Vec<f64> = (0..300)
                .map(|_| {
                    let (mut a, mut b) = (0.0, 0.0);
                    for _ in 0..v.len() {
                        let x = val(&v, boot.below(v.len()));
                        a += x.xy;
                        b += x.xx;
                    }
                    a / b
                })
                .collect();
            let _ = writeln!(
                s,
                "{sym}\t{}\t{n}\t{}\t{:.3}\t{:.3}\t{:.3}",
                val(&RAW_NAMES, bin),
                v.len(),
                xy / xx,
                quantile(&mut draws, 0.025),
                quantile(&mut draws, 0.975)
            );
        }
        std::fs::write(out.join("m2-gap-raw.tsv"), s)?;
        Ok(())
    }
}
