//! M2: the step of the index after a jump of the futures (the knee), M2b: steps of the index with quiet futures, the implied weight by month, three jumps by hand.

use super::data::Coin;
use super::m1::month;
use super::stats::{lad_slope, quantile, slot, val, Boot};
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

const ON: [usize; 5] = [1, 2, 3, 5, 10];
const SIZES: [(f64, f64, &str); 8] = [
    (1.0, 2.0, "1-2"),
    (2.0, 3.0, "2-3"),
    (3.0, 4.0, "3-4"),
    (4.0, 5.0, "4-5"),
    (5.0, 6.0, "5-6"),
    (6.0, 8.0, "6-8"),
    (8.0, 10.0, "8-10"),
    (10.0, 1e9, "10+"),
];
const KNEES: [f64; 11] = [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0, 15.0, 1e9];
const GROUPS: [&str; 4] = ["own 0", "own under 0.25", "own 0.25+", "no weights"];
const DRAWS: usize = 200;

/// (month, coin) -> today's weight and the (jump, index step) pairs.
type CoinMonths = HashMap<(&'static str, usize), (f64, Vec<(f64, f64)>)>;

/// One jump. All moves in %, signed by the way of the jump.
#[derive(Clone)]
struct Jump {
    coin: usize,
    day: i64,
    month: &'static str,
    window: usize,
    group: &'static str,
    w: f64,
    old: bool,
    /// the jump was already there 500 ms before the stamp
    stood: bool,
    x: f64,
    /// by `ON`: the index's step from the row before the jump, the futures' move up to that row's stamp
    y: [f64; 5],
    fx: [f64; 5],
    /// the same against the median of the index of the 10 rows before the jump
    gap: [f64; 5],
    over: [f64; 5],
}

struct Step {
    group: &'static str,
    sym: String,
    day: i64,
    t: i64,
    size: f64,
    before: f64,
    after: f64,
    w: f64,
}

#[derive(Default)]
pub struct Acc {
    jumps: Vec<Jump>,
    steps: Vec<Step>,
    rows: BTreeMap<&'static str, u64>,
    /// (coin, stamp) -> the rows around a jump of 5 % and more with a weight of 0.25 and more
    hand: BTreeMap<(String, i64), String>,
}

impl Acc {
    pub fn coin(&mut self, c: &Coin) {
        let n = c.t.len();
        let run = |j: usize| usize::try_from(val(&c.run, j)).unwrap_or(0);
        let istep = |k: usize| c.index(k) / c.index(k - 1) - 1.0;
        let group = c.group();
        *self.rows.entry(group).or_default() += u64::try_from(n).unwrap_or(0);
        // M2b: the index steps 3 % and more, the futures do not move 1 % a second in the last 3 s
        for j in 3..n {
            if run(j) < 3 || (j - 3..=j).any(|k| val(&c.f[0], k) <= 0) {
                continue;
            }
            let s = istep(j);
            if s.abs() < 0.03 {
                continue;
            }
            let quiet = (j - 2..=j).all(|k| (c.fut(0, k) / c.fut(0, k - 1) - 1.0).abs() < 0.01)
                && (c.fut(0, j) / c.fut(0, j - 3) - 1.0).abs() < 0.01;
            if quiet {
                self.steps.push(Step {
                    group,
                    sym: c.name.clone(),
                    day: val(&c.t, j) / 86_400_000,
                    t: val(&c.t, j),
                    size: s.abs() * 100.0,
                    before: (c.fut(0, j - 1) / c.index(j - 1) - 1.0) * 100.0,
                    after: (c.fut(0, j) / c.index(j) - 1.0) * 100.0,
                    w: c.w.unwrap_or(-1.0),
                });
            }
        }
        for window in [1usize, 3] {
            let mut free = 0;
            for j in window + 10..n.saturating_sub(9) {
                if j < free || run(j + 9) < window + 19 {
                    continue;
                }
                let b = j - window;
                if (b - 10..j + 10).any(|k| val(&c.f[0], k) <= 0) {
                    continue;
                }
                let raw = c.fut(0, j) / c.fut(0, b) - 1.0;
                if raw.abs() < 0.01 {
                    continue;
                }
                if (b - 9..=b).any(|k| istep(k).abs() >= 0.005)
                    || (c.index(b) / c.index(b - 10) - 1.0).abs() >= 0.01
                    || (c.fut(0, b) / c.index(b) - 1.0).abs() >= 0.01
                {
                    continue;
                }
                free = j + 60;
                let way = raw.signum();
                let mut before: Vec<f64> = (b - 9..=b).map(|k| c.index(k)).collect();
                let mid = quantile(&mut before, 0.5);
                let pct = |a: f64, b: f64| way * (a / b - 1.0) * 100.0;
                let mut jump = Jump {
                    coin: c.id,
                    day: val(&c.t, j) / 86_400_000,
                    month: month(val(&c.t, j)),
                    window,
                    group,
                    w: c.w.unwrap_or(-1.0),
                    old: c.old,
                    stood: val(&c.f[2], j) > 0
                        && pct(c.fut(2, j), c.fut(0, b)) >= 0.8 * raw.abs() * 100.0,
                    x: raw.abs() * 100.0,
                    y: [0.0; 5],
                    fx: [0.0; 5],
                    gap: [0.0; 5],
                    over: [0.0; 5],
                };
                for (at, k) in ON.iter().enumerate() {
                    let r = j + k - 1;
                    *slot(&mut jump.y, at) = pct(c.index(r), c.index(b));
                    *slot(&mut jump.fx, at) = pct(c.fut(0, r), c.fut(0, b));
                    *slot(&mut jump.gap, at) = pct(c.fut(0, r), mid);
                    *slot(&mut jump.over, at) = pct(c.index(r), mid);
                }
                if window == 1 && jump.stood && jump.x >= 5.0 && jump.w >= 0.25 {
                    let mut s = String::new();
                    let held = |f: f64, i: f64| (f / i - 1.0).clamp(-0.05, 0.05);
                    let base = c.index(b);
                    for k in b - 3..(b + 13).min(n) {
                        let rule = base
                            * (1.0 + jump.w * (held(c.fut(0, k), base) - held(c.fut(0, b), base)));
                        let _ = writeln!(
                            s,
                            "{}\t{}\t{}\t{:+}\t{}\t{:.8}\t{:.8}\t{:.8}\t{rule:.8}",
                            c.name,
                            jump.w,
                            val(&c.t, k),
                            f64_from_i64(val(&c.t, k) - val(&c.t, b)) / 1000.0,
                            chrono::DateTime::from_timestamp_millis(val(&c.t, k))
                                .map_or_else(String::new, |d| d
                                    .format("%m-%d %H:%M:%S")
                                    .to_string()),
                            c.fut(0, k),
                            c.index(k),
                            c.mark(k)
                        );
                    }
                    self.hand.insert((c.name.clone(), val(&c.t, j)), s);
                }
                self.jumps.push(jump);
            }
        }
    }

    pub fn merge(&mut self, o: Acc) {
        self.jumps.extend(o.jumps);
        self.steps.extend(o.steps);
        for (k, v) in o.rows {
            *self.rows.entry(k).or_default() += v;
        }
        self.hand.extend(o.hand);
    }

    pub fn write(&mut self, out: &Path) -> Result<()> {
        self.jumps.sort_by(|a, b| {
            (a.window, a.coin, a.day)
                .cmp(&(b.window, b.coin, b.day))
                .then(a.x.total_cmp(&b.x))
        });
        self.sizes(out)?;
        self.fits(out)?;
        self.implied(out)?;
        self.quiet_steps(out)?;
        let mut s = String::from("sym\tweight\tstamp_ms\ts_from_before\tutc\tfutures_last\tindex\tmark\trule_others_held\n");
        let n = self.hand.len();
        let picked: Vec<usize> = [n / 6, n / 2, n * 5 / 6]
            .into_iter()
            .filter(|&k| k < n)
            .collect();
        for (at, v) in self.hand.values().enumerate() {
            if picked.contains(&at) {
                s.push_str(v);
            }
        }
        let _ = writeln!(s, "# jumps of 5 % and more in one second, standing 500 ms before, weight 0.25+: {n}; shown: the ones at 1/6, 1/2 and 5/6 of the list by coin and time");
        std::fs::write(out.join("m2-hand.tsv"), s)?;
        Ok(())
    }

    fn sizes(&self, out: &Path) -> Result<()> {
        let mut s = String::from("window_s\tgroup\tsample\tjump_pct\trows_on\tn\tcoin_days\tcoins\tweight\tindex_step_q25\tmedian\tq75\tstep_over_jump_q25\tmedian\tq75\tstep_over_weight_median\n");
        for window in [1usize, 3] {
            for group in GROUPS {
                for (sample, stood) in [("all", false), ("stood", true)] {
                    for (lo, hi, name) in SIZES {
                        let set: Vec<&Jump> = self
                            .jumps
                            .iter()
                            .filter(|j| {
                                j.window == window
                                    && j.group == group
                                    && (!stood || j.stood)
                                    && j.x >= lo
                                    && j.x < hi
                            })
                            .collect();
                        if set.is_empty() {
                            continue;
                        }
                        let days: BTreeSet<(usize, i64)> =
                            set.iter().map(|j| (j.coin, j.day)).collect();
                        let coins: BTreeSet<usize> = set.iter().map(|j| j.coin).collect();
                        let mut w: Vec<f64> = set.iter().map(|j| j.w).collect();
                        let w = quantile(&mut w, 0.5);
                        for (at, k) in ON.iter().enumerate() {
                            let mut y: Vec<f64> = set.iter().map(|j| val(&j.y, at)).collect();
                            let mut r: Vec<f64> = set.iter().map(|j| val(&j.y, at) / j.x).collect();
                            let mut o: Vec<f64> = set
                                .iter()
                                .filter(|j| j.w > 0.0)
                                .map(|j| val(&j.y, at) / j.w)
                                .collect();
                            let _ = writeln!(
                                s,
                                "{window}\t{group}\t{sample}\t{name}\t{k}\t{}\t{}\t{}\t{w:.2}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
                                set.len(),
                                days.len(),
                                coins.len(),
                                quantile(&mut y, 0.25),
                                quantile(&mut y, 0.5),
                                quantile(&mut y, 0.75),
                                quantile(&mut r, 0.25),
                                quantile(&mut r, 0.5),
                                quantile(&mut r, 0.75),
                                quantile(&mut o, 0.5),
                            );
                        }
                    }
                }
            }
        }
        std::fs::write(out.join("m2-sizes.tsv"), s)?;
        Ok(())
    }

    /// The slopes under and over 5 % and the best knee of `y = a * min(x, c)`, with bands by coin-days.
    fn fits(&self, out: &Path) -> Result<()> {
        let mut s = String::from("window_s\tgroup\tform\trows_on\tn_under\tn_over\tslope_under\tlo\thi\tslope_over\tlo\thi\tover_less_under_lo\thi\tknee\tshare_of_draws_knee_4_to_6\tshare_of_draws_no_knee\terr_knee_over_err_line\tweight\n");
        for window in [1usize, 3] {
            for group in [
                "own 0",
                "own under 0.25",
                "own 0.25+",
                "own 0.25+ old",
                "own 0.25+ new",
                "no weights",
            ] {
                let set: Vec<&Jump> = self
                    .jumps
                    .iter()
                    .filter(|j| j.window == window && j.stood)
                    .filter(|j| match group {
                        "own 0.25+ old" => j.group == "own 0.25+" && j.old,
                        "own 0.25+ new" => j.group == "own 0.25+" && !j.old,
                        g => j.group == g,
                    })
                    .collect();
                if set.len() < 30 {
                    continue;
                }
                let mut w: Vec<f64> = set.iter().map(|j| j.w).collect();
                let w = quantile(&mut w, 0.5);
                for (at, k) in ON
                    .iter()
                    .enumerate()
                    .filter(|x| [1, 2, 3, 10].contains(x.1))
                {
                    for form in [
                        "index step on the jump",
                        "index step on the futures at that row",
                        "index less median on futures less median",
                    ] {
                        // coin-day -> (x, y)
                        let mut days: BTreeMap<(usize, i64), Vec<(f64, f64)>> = BTreeMap::new();
                        for j in &set {
                            let (x, y) = match form {
                                "index step on the jump" => (j.x, val(&j.y, at)),
                                "index step on the futures at that row" => {
                                    (val(&j.fx, at), val(&j.y, at))
                                }
                                _ => (val(&j.gap, at), val(&j.over, at)),
                            };
                            if x >= 1.0 {
                                days.entry((j.coin, j.day)).or_default().push((x, y));
                            }
                        }
                        let groups: Vec<&Vec<(f64, f64)>> = days.values().collect();
                        let all: Vec<(f64, f64)> =
                            groups.iter().flat_map(|v| v.iter().copied()).collect();
                        let under: Vec<(f64, f64)> =
                            all.iter().copied().filter(|p| p.0 < 5.0).collect();
                        let over: Vec<(f64, f64)> =
                            all.iter().copied().filter(|p| p.0 >= 5.0).collect();
                        let (a, b) = (lad_slope(&mut under.clone()), lad_slope(&mut over.clone()));
                        let fit = |pairs: &[(f64, f64)], c: f64| -> f64 {
                            let mut p: Vec<(f64, f64)> =
                                pairs.iter().map(|&(x, y)| (x.min(c), y)).collect();
                            let a = lad_slope(&mut p);
                            p.iter().map(|&(x, y)| (y - a * x).abs()).sum()
                        };
                        let best = |pairs: &[(f64, f64)]| -> (f64, f64) {
                            KNEES
                                .iter()
                                .map(|&c| (c, fit(pairs, c)))
                                .min_by(|a, b| a.1.total_cmp(&b.1))
                                .unwrap_or((f64::NAN, f64::NAN))
                        };
                        let (knee, err) = best(&all);
                        let line = fit(&all, 1e9);
                        let mut boot = Boot::new();
                        let (mut under_d, mut over_d, mut diff) =
                            (Vec::new(), Vec::new(), Vec::new());
                        let (mut near, mut none) = (0usize, 0usize);
                        for _ in 0..DRAWS {
                            let mut p: Vec<(f64, f64)> = Vec::with_capacity(all.len());
                            for _ in 0..groups.len() {
                                p.extend_from_slice(
                                    val(&groups, boot.below(groups.len())).as_slice(),
                                );
                            }
                            let u = lad_slope(
                                &mut p.iter().copied().filter(|p| p.0 < 5.0).collect::<Vec<_>>(),
                            );
                            let o = lad_slope(
                                &mut p.iter().copied().filter(|p| p.0 >= 5.0).collect::<Vec<_>>(),
                            );
                            under_d.push(u);
                            over_d.push(o);
                            diff.push(o - u);
                            let (c, _) = best(&p);
                            near += usize::from((4.0..=6.0).contains(&c));
                            none += usize::from(c > 100.0);
                        }
                        let _ = writeln!(
                            s,
                            "{window}\t{group}\t{form}\t{k}\t{}\t{}\t{a:.3}\t{:.3}\t{:.3}\t{b:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{:.2}\t{:.2}\t{:.3}\t{w:.2}",
                            under.len(),
                            over.len(),
                            quantile(&mut under_d, 0.025),
                            quantile(&mut under_d, 0.975),
                            quantile(&mut over_d, 0.025),
                            quantile(&mut over_d, 0.975),
                            quantile(&mut diff, 0.025),
                            quantile(&mut diff, 0.975),
                            if knee > 100.0 { "none".to_string() } else { knee.to_string() },
                            f64_from_usize(near) / f64_from_usize(DRAWS),
                            f64_from_usize(none) / f64_from_usize(DRAWS),
                            err / line,
                        );
                    }
                }
            }
        }
        std::fs::write(out.join("m2-fits.tsv"), s)?;
        Ok(())
    }

    /// Are today's weights those of the month: the slope of a coin in jumps of 1 - 4 % against its weight of today.
    fn implied(&self, out: &Path) -> Result<()> {
        let mut by: CoinMonths = HashMap::new();
        for j in self
            .jumps
            .iter()
            .filter(|j| j.window == 1 && j.stood && j.w >= 0.0 && j.x < 4.0)
        {
            let e = by.entry((j.month, j.coin)).or_insert((j.w, Vec::new()));
            e.1.push((j.x, j.y[2]));
        }
        let mut s = String::from("month\ttoday_weight\tcoin_months\tslope_median\tq25\tq75\tshare_within_0.1_of_weight\n");
        let mut table: BTreeMap<(&str, &str), Vec<(f64, f64)>> = BTreeMap::new();
        for ((mo, _), (w, mut p)) in by {
            if p.len() < 5 {
                continue;
            }
            let g = if w <= 0.0 {
                "0"
            } else if w < 0.25 {
                "under 0.25"
            } else if w < 0.4 {
                "0.25 - 0.4"
            } else {
                "0.4+"
            };
            table
                .entry((mo, g))
                .or_default()
                .push((w, lad_slope(&mut p)));
        }
        for ((mo, g), v) in table {
            let mut a: Vec<f64> = v.iter().map(|x| x.1).collect();
            let close = v.iter().filter(|x| (x.0 - x.1).abs() <= 0.1).count();
            let _ = writeln!(
                s,
                "{mo}\t{g}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.2}",
                v.len(),
                quantile(&mut a, 0.5),
                quantile(&mut a, 0.25),
                quantile(&mut a, 0.75),
                f64_from_usize(close) / f64_from_usize(v.len())
            );
        }
        std::fs::write(out.join("m2-weight-by-month.tsv"), s)?;
        Ok(())
    }

    fn quiet_steps(&self, out: &Path) -> Result<()> {
        let mut s = String::from("group\tgap_before\trows\tcoin_days\tcoins\tsize_q25\tmedian\tq75\tshare_gap_smaller_after\n");
        for group in GROUPS {
            for (lo, hi, name) in [
                (0.0, 1.0, "under 1"),
                (1.0, 3.0, "1 - 3"),
                (3.0, 7.0, "3 - 7"),
                (7.0, 1e9, "7+"),
            ] {
                let v: Vec<&Step> = self
                    .steps
                    .iter()
                    .filter(|x| x.group == group && x.before.abs() >= lo && x.before.abs() < hi)
                    .collect();
                if v.is_empty() {
                    continue;
                }
                let days: BTreeSet<(&str, i64)> =
                    v.iter().map(|x| (x.sym.as_str(), x.day)).collect();
                let coins: BTreeSet<&str> = v.iter().map(|x| x.sym.as_str()).collect();
                let mut size: Vec<f64> = v.iter().map(|x| x.size).collect();
                let less = v.iter().filter(|x| x.after.abs() < x.before.abs()).count();
                let _ = writeln!(
                    s,
                    "{group}\t{name}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
                    v.len(),
                    days.len(),
                    coins.len(),
                    quantile(&mut size, 0.25),
                    quantile(&mut size, 0.5),
                    quantile(&mut size, 0.75),
                    f64_from_usize(less) / f64_from_usize(v.len())
                );
            }
        }
        // the sizes, in bins of 0.25 points: does anything stand at a level
        s.push_str("\nsize_from\trows\tcoins\n");
        let mut bins: BTreeMap<u32, (usize, BTreeSet<&str>)> = BTreeMap::new();
        for x in &self.steps {
            let mut k = 12u32;
            while k < 48 && x.size >= f64::from(k + 1) * 0.25 {
                k += 1;
            }
            let e = bins.entry(k).or_default();
            e.0 += 1;
            e.1.insert(&x.sym);
        }
        for (k, (n, coins)) in bins {
            let _ = writeln!(s, "{}\t{n}\t{}", f64::from(k) * 0.25, coins.len());
        }
        let total: u64 = self.rows.values().sum();
        let _ = writeln!(s, "# rows read {total}; by group {:?}", self.rows);
        std::fs::write(out.join("m2b-steps.tsv"), s)?;
        let mut all = String::from("sym\tgroup\tweight\tstamp_ms\tsize\tgap_before\tgap_after\n");
        let mut v: Vec<&Step> = self.steps.iter().collect();
        v.sort_by(|a, b| (&a.sym, a.t).cmp(&(&b.sym, b.t)));
        for x in v {
            let _ = writeln!(
                all,
                "{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}",
                x.sym, x.group, x.w, x.t, x.size, x.before, x.after
            );
        }
        std::fs::write(out.join("m2b-rows.tsv"), all)?;
        Ok(())
    }
}
