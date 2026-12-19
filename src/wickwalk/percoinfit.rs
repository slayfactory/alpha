//! TK-1125 per-coin protocol v6 (PS-1423, L-1021), the fit, the picks, the labels and both nulls (Rust, rule В-339). Reads the records of `percoinrun::records` (counts of the walks, no new walk).
//!
//! Owner words: «задача стояла такая что каждая монета индивидуальна».
//! Every rule is the registered text `kb/task/TK-1125/per-coin-prereg.md` (v6): rule (i) pooled median of S fills ≥ 15, rule (ii) n_aff ≥ 2 on an option that can act in the test month, the pick bar
//! `k ≥ 5 n_m(x, o)` of the option's own informative months ranked by the share `k / (8 n_m(x, o))`, AP, c*, the labels of a coin (§ 11), the two nulls (SH: the picks permuted among R; SEL: a random eligible option
//! per coin; 1 000 draws each, `Pcg64(7 + i)` and `Pcg64(100007 + i)`), the table label of the test month. The draws are lookups of per-coin labels computed once (the walker is per-coin independent, E3 / E5).

use super::percoinrun::{FIRST_CUT, N1, OPTIONS, OPTION_NAMES};
use super::sizeinputs::read_b_capitals;
use crate::wicknull::rng::Pcg64;
use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const NOPT: usize = OPTIONS.len();

#[derive(Clone, Debug)]
struct Rec {
    cap: f64,
    dd_s: f64,
    net_s: f64,
    n_s: usize,
    dd_o: f64,
    net_o: f64,
    aff: Vec<String>,
    lo: f64,
    hi: f64,
}

/// A month of records: per (part tag, coin) the S line and the option lines.
struct Month {
    parts: Vec<String>,
    by: HashMap<(String, String), Vec<Option<Rec>>>,
}

impl Month {
    fn coins(&self) -> BTreeSet<String> {
        self.by.keys().map(|k| k.1.clone()).collect()
    }
    fn rec(&self, part: &str, sym: &str, oi: usize) -> Option<&Rec> {
        self.by
            .get(&(part.to_string(), sym.to_string()))
            .and_then(|v| v.get(oi + 1))
            .and_then(Option::as_ref)
    }
    fn s_rec(&self, part: &str, sym: &str) -> Option<&Rec> {
        self.by
            .get(&(part.to_string(), sym.to_string()))
            .and_then(|v| v.first())
            .and_then(Option::as_ref)
    }
    fn n_s(&self, part: &str, sym: &str) -> usize {
        self.s_rec(part, sym).map_or(0, |r| r.n_s)
    }
    fn has_fills(&self, sym: &str) -> bool {
        self.parts.iter().any(|p| self.n_s(p, sym) > 0)
    }
}

fn num(x: &str) -> f64 {
    x.parse::<f64>().unwrap_or(f64::NAN)
}

fn read_month(path: &Path) -> Result<Month> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut by: HashMap<(String, String), Vec<Option<Rec>>> = HashMap::new();
    let mut parts = BTreeSet::new();
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let [part, sym, opt, cap, dd_s, net_s, n_s, dd_o, net_o, _n_aff, aff, lo, hi] =
            f.as_slice()
        else {
            bail!(
                "{}: record line {l:?} has {} fields, expected 13",
                path.display(),
                f.len()
            );
        };
        let oi: usize = opt.parse().unwrap_or(0);
        let rec = Rec {
            cap: num(cap),
            dd_s: num(dd_s),
            net_s: num(net_s),
            n_s: n_s.parse().unwrap_or(0),
            dd_o: num(dd_o),
            net_o: num(net_o),
            aff: if aff.is_empty() {
                Vec::new()
            } else {
                aff.split(';').map(str::to_string).collect()
            },
            lo: num(lo),
            hi: num(hi),
        };
        parts.insert((*part).to_string());
        let v = by
            .entry(((*part).to_string(), (*sym).to_string()))
            .or_insert_with(|| vec![None; NOPT + 1]);
        if let Some(slot) = v.get_mut(oi) {
            *slot = Some(rec);
        }
    }
    Ok(Month {
        parts: parts.into_iter().collect(),
        by,
    })
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n == 0 {
        return 0.0;
    }
    let (a, b) = (
        v.get(n / 2).copied().unwrap_or(0.0),
        v.get((n - 1) / 2).copied().unwrap_or(0.0),
    );
    (a + b) / 2.0
}

fn count_f(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The gain in pp of the coin's capital and the money rule (net_o >= 0.90 net_S when net_S > 0, else net_o >= net_S) of a record.
fn gain_pp(r: &Rec) -> f64 {
    (r.dd_s - r.dd_o) / r.cap * 100.0
}

fn money_ok(r: &Rec) -> bool {
    if r.net_s > 0.0 {
        r.net_o >= 0.90 * r.net_s
    } else {
        r.net_o >= r.net_s
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lab {
    Holds,
    Worse,
    Empty,
    Mixed,
}

impl Lab {
    fn name(self) -> &'static str {
        match self {
            Lab::Holds => "HOLDS",
            Lab::Worse => "WORSE",
            Lab::Empty => "EMPTY",
            Lab::Mixed => "MIXED",
        }
    }
}

/// The inputs of one test: the fit months in time order, the test month, the capital coins of the month before the first fit month and of each fit month.
pub struct FitInput {
    pub fit: Vec<(String, PathBuf)>,
    pub test: (String, PathBuf),
    pub caps: Vec<BTreeSet<String>>, // [month before the first fit month, fit 1, fit 2, ...]
    pub draws: usize,
    pub min_fit: f64,
    pub min_test: f64,
    pub need_fit: usize,
    pub need_r: usize,
    pub hold_min: usize,
    pub out: PathBuf,
}

struct Pick {
    k: usize,
    n_m: usize,
    share: f64,
    mean_gain: f64,
}

/// Whether option `oi` can act on `sym` in the fit month `mi` (a cut needs a capital in the month before).
fn acts_in_fit(inp: &FitInput, sym: &str, oi: usize, mi: usize) -> bool {
    if (FIRST_CUT..N1).contains(&oi) {
        inp.caps.get(mi).is_some_and(|c| c.contains(sym))
    } else {
        true
    }
}

/// Whether option `oi` can act on `sym` in the test month (a cut needs a capital in the last fit month).
fn acts_in_test(inp: &FitInput, sym: &str, oi: usize) -> bool {
    if (FIRST_CUT..N1).contains(&oi) {
        inp.caps.last().is_some_and(|c| c.contains(sym))
    } else {
        true
    }
}

struct FitCoin {
    sym: String,
    median_fills: f64,
    fitted: bool,
    n_eligible: usize,
    eligible: Vec<usize>,
    picks: Vec<Pick>,
    pick: Option<usize>,
    ap: Option<usize>,
}

fn fit_coin(inp: &FitInput, fit: &[Month], sym: &str) -> FitCoin {
    let part_tags: Vec<String> = fit.first().map(|m| m.parts.clone()).unwrap_or_default();
    let mut sums: Vec<f64> = part_tags
        .iter()
        .map(|p| fit.iter().map(|m| count_f(m.n_s(p, sym))).sum())
        .collect();
    let median_fills = median(&mut sums);
    let rule_i = median_fills >= inp.min_fit;
    let mut picks: Vec<Pick> = Vec::new();
    let mut eligible = Vec::new();
    for oi in 0..NOPT {
        let mut keys: BTreeSet<&str> = BTreeSet::new();
        let (mut k, mut n_m, mut gains, mut parts_n) = (0usize, 0usize, 0.0f64, 0usize);
        for (mi, m) in fit.iter().enumerate() {
            if !(m.has_fills(sym) && acts_in_fit(inp, sym, oi, mi)) {
                continue;
            }
            n_m += 1;
            for p in &m.parts {
                let Some(r) = m.rec(p, sym, oi) else { continue };
                for a in &r.aff {
                    keys.insert(a.as_str());
                }
                let g = gain_pp(r);
                gains += g;
                parts_n += 1;
                if g >= 1.0 && money_ok(r) && r.lo.is_finite() && r.lo >= 1.0 {
                    k += 1;
                }
            }
        }
        let n_aff = keys.len();
        let can_test = acts_in_test(inp, sym, oi);
        let el = n_aff >= 2 && n_m >= 1 && can_test;
        if el {
            eligible.push(oi);
        }
        let share = if n_m > 0 {
            count_f(k) / (8.0 * count_f(n_m))
        } else {
            0.0
        };
        picks.push(Pick {
            k,
            n_m,
            share,
            mean_gain: if parts_n > 0 {
                gains / count_f(parts_n)
            } else {
                0.0
            },
        });
    }
    let fitted = rule_i && !eligible.is_empty();
    // the pick: the eligible options that pass 5 n_m, the largest share, then the mean gain, then the grid order
    let mut best: Option<usize> = None;
    let mut worst: Option<usize> = None;
    for oi in &eligible {
        let Some(p) = picks.get(*oi) else { continue };
        if p.k >= 5 * p.n_m {
            let better = best.and_then(|b| picks.get(b)).is_none_or(|b| {
                p.share > b.share + 1e-12
                    || ((p.share - b.share).abs() <= 1e-12 && p.mean_gain > b.mean_gain + 1e-12)
            });
            if better {
                best = Some(*oi);
            }
        }
        let lower = worst.and_then(|b| picks.get(b)).is_none_or(|b| {
            p.share < b.share - 1e-12
                || ((p.share - b.share).abs() <= 1e-12 && p.mean_gain <= b.mean_gain - 1e-12)
        });
        // AP: the smallest share, ties the smaller mean gain, then the later grid order (the later option wins an exact tie)
        let tie_later = worst.and_then(|b| picks.get(b)).is_some_and(|b| {
            (p.share - b.share).abs() <= 1e-12 && (p.mean_gain - b.mean_gain).abs() <= 1e-12
        });
        if lower || tie_later {
            worst = Some(*oi);
        }
    }
    FitCoin {
        sym: sym.to_string(),
        median_fills,
        fitted,
        n_eligible: eligible.len(),
        eligible,
        picks,
        pick: if fitted { best } else { None },
        ap: if fitted { worst } else { None },
    }
}

/// The label of one coin on one option in the test month (§ 11): HOLDS / WORSE in at least `hold_min` of the parts and n_aff(test) >= 2.
fn test_label(inp: &FitInput, test: &Month, sym: &str, oi: usize) -> (Lab, usize, usize, usize) {
    let mut keys: BTreeSet<&str> = BTreeSet::new();
    let (mut holds, mut worse) = (0usize, 0usize);
    for p in &test.parts {
        let Some(r) = test.rec(p, sym, oi) else {
            continue;
        };
        for a in &r.aff {
            keys.insert(a.as_str());
        }
        let g = gain_pp(r);
        if g >= 1.0 && money_ok(r) && r.lo.is_finite() && r.lo >= 1.0 {
            holds += 1;
        }
        if g <= -1.0 && r.hi.is_finite() && r.hi <= -1.0 {
            worse += 1;
        }
    }
    let lab = if keys.len() < 2 || !acts_in_test(inp, sym, oi) {
        Lab::Empty
    } else if holds >= inp.hold_min {
        Lab::Holds
    } else if worse >= inp.hold_min {
        Lab::Worse
    } else {
        Lab::Mixed
    };
    (lab, holds, worse, keys.len())
}

fn perm(n: usize, rng: &mut Pcg64) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = usize::try_from(rng.next_u64() % u64::try_from(i + 1).unwrap_or(1)).unwrap_or(0);
        v.swap(i, j);
    }
    v
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / count_f(v.len())
    }
}

/// `alpha-wick percoin fit`: the picks, the table of every coin of R, both nulls and the label of the test month.
pub fn fit(inp: &FitInput) -> Result<()> {
    let fit_m: Vec<Month> = inp
        .fit
        .iter()
        .map(|(_, p)| read_month(p))
        .collect::<Result<_>>()?;
    let test = read_month(&inp.test.1)?;
    fs::create_dir_all(&inp.out)?;
    let mut all: BTreeSet<String> = BTreeSet::new();
    for m in &fit_m {
        all.extend(m.coins());
    }
    let coins: Vec<FitCoin> = all.iter().map(|s| fit_coin(inp, &fit_m, s)).collect();
    let n_fit = coins.iter().filter(|c| c.fitted).count();
    // R: fitted, a pick that is not off, >= min_test S fills in the test month (median over the parts)
    let mut r_list: Vec<&FitCoin> = Vec::new();
    for c in &coins {
        if c.pick.is_none() {
            continue;
        }
        let mut v: Vec<f64> = test
            .parts
            .iter()
            .map(|p| count_f(test.n_s(p, &c.sym)))
            .collect();
        if median(&mut v) >= inp.min_test {
            r_list.push(c);
        }
    }
    let tm = &inp.test.0;
    let mut f = String::from(
        "sym,fitted,median_fit_fills,eligible_options,pick,k,n_m,share,mean_gain_pp,ap,in_R\n",
    );
    for c in &coins {
        let pk = c.pick.and_then(|o| c.picks.get(o));
        let name = |o: Option<usize>| {
            o.and_then(|x| OPTION_NAMES.get(x))
                .copied()
                .unwrap_or("off")
        };
        let _ = writeln!(
            f,
            "{},{},{:.1},{},{},{},{},{:.3},{:.2},{},{}",
            c.sym,
            c.fitted,
            c.median_fills,
            c.n_eligible,
            name(c.pick),
            pk.map_or(0, |p| p.k),
            pk.map_or(0, |p| p.n_m),
            pk.map_or(0.0, |p| p.share),
            pk.map_or(0.0, |p| p.mean_gain),
            name(c.ap),
            r_list.iter().any(|r| r.sym == c.sym)
        );
    }
    fs::write(inp.out.join(format!("picks-{tm}.csv")), &f)?;
    // step 0c (§ 10): the counts that need no dd or money of the test month, and the sha256 of the frozen picks
    let sha: String = Sha256::digest(f.as_bytes())
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        });
    let mut s0 = String::new();
    let _ = writeln!(s0, "# step 0c, test month {tm}: counts only, before any dd or money of the test month is used\n");
    let _ = writeln!(s0, "- picks file sha256 {sha}");
    let _ = writeln!(
        s0,
        "- n_fit (rule (i) and (ii)) = {n_fit} (bar {}); |R| = {} (bar {}); {}",
        inp.need_fit,
        r_list.len(),
        inp.need_r,
        if r_list.len() < inp.need_r || n_fit < inp.need_fit {
            "BLIND by the counts"
        } else {
            "not BLIND by the counts"
        }
    );
    let _ = writeln!(
        s0,
        "- coins of R by number of eligible options (G6): 1: {}, 2 – 4: {}, >= 5: {}\n",
        r_list.iter().filter(|c| c.n_eligible == 1).count(),
        r_list
            .iter()
            .filter(|c| (2..=4).contains(&c.n_eligible))
            .count(),
        r_list.iter().filter(|c| c.n_eligible >= 5).count()
    );
    let _ = writeln!(s0, "| coin of R | eligible options and n_m(x, o) | pick | k | n_m(x, o) |\n|---|---|---|---|---|");
    for c in &r_list {
        let el: Vec<String> = c
            .eligible
            .iter()
            .filter_map(|&o| Some(format!("{} {}", OPTION_NAMES.get(o)?, c.picks.get(o)?.n_m)))
            .collect();
        let pk = c.pick.and_then(|o| c.picks.get(o));
        let _ = writeln!(
            s0,
            "| {} | {} | {} | {} | {} |",
            c.sym,
            el.join(", "),
            c.pick
                .and_then(|o| OPTION_NAMES.get(o))
                .copied()
                .unwrap_or("off"),
            pk.map_or(0, |p| p.k),
            pk.map_or(0, |p| p.n_m)
        );
    }
    fs::write(inp.out.join(format!("step0c-{tm}.md")), s0)?;
    println!(
        "FROZEN picks-{tm}.csv sha256 {sha} n_fit {n_fit} R {}",
        r_list.len()
    );
    // labels of every coin of R on every option
    let mut lab: HashMap<(String, usize), (Lab, usize, usize, usize)> = HashMap::new();
    for c in &r_list {
        for oi in 0..NOPT {
            lab.insert((c.sym.clone(), oi), test_label(inp, &test, &c.sym, oi));
        }
    }
    let l_of = |sym: &str, oi: usize| lab.get(&(sym.to_string(), oi)).map_or(Lab::Empty, |x| x.0);
    let n_hold = r_list
        .iter()
        .filter(|c| c.pick.is_some_and(|o| l_of(&c.sym, o) == Lab::Holds))
        .count();
    let n_worse = r_list
        .iter()
        .filter(|c| c.pick.is_some_and(|o| l_of(&c.sym, o) == Lab::Worse))
        .count();
    let n_hold_ap = r_list
        .iter()
        .filter(|c| c.ap.is_some_and(|o| l_of(&c.sym, o) == Lab::Holds))
        .count();
    let n_worse_ap = r_list
        .iter()
        .filter(|c| c.ap.is_some_and(|o| l_of(&c.sym, o) == Lab::Worse))
        .count();
    // c*: the one config on the fit parts, rule A of PS-1420 on the 16 gate and cut cells (NS is not in c*: a comparison column, named in the README)
    let cstar = one_config(inp, &fit_m);
    let n_hold_c = cstar.map_or(0, |oi| {
        r_list
            .iter()
            .filter(|c| l_of(&c.sym, oi) == Lab::Holds)
            .count()
    });
    let n_worse_c = cstar.map_or(0, |oi| {
        r_list
            .iter()
            .filter(|c| l_of(&c.sym, oi) == Lab::Worse)
            .count()
    });
    // the nulls: lookups
    let syms: Vec<&str> = r_list.iter().map(|c| c.sym.as_str()).collect();
    let picks: Vec<usize> = r_list.iter().filter_map(|c| c.pick).collect();
    let mut sh: Vec<usize> = Vec::with_capacity(inp.draws);
    let mut sel: Vec<usize> = Vec::with_capacity(inp.draws);
    for d in 0..inp.draws {
        let mut rng = Pcg64::new(u32::try_from(7 + d).unwrap_or(7));
        let pm = perm(syms.len(), &mut rng);
        let h = syms
            .iter()
            .zip(&pm)
            .filter(|(s, &j)| picks.get(j).is_some_and(|&o| l_of(s, o) == Lab::Holds))
            .count();
        sh.push(h);
        let mut rng = Pcg64::new(u32::try_from(100_007 + d).unwrap_or(100_007));
        let mut h2 = 0usize;
        for c in &r_list {
            let n = c.eligible.len();
            if n == 0 {
                continue;
            }
            let j = usize::try_from(rng.next_u64() % u64::try_from(n).unwrap_or(1)).unwrap_or(0);
            if c.eligible
                .get(j)
                .is_some_and(|&o| l_of(&c.sym, o) == Lab::Holds)
            {
                h2 += 1;
            }
        }
        sel.push(h2);
    }
    let ge = |v: &[usize], x: usize| v.iter().filter(|&&y| y >= x).count();
    let (c_sh, c_sel) = (ge(&sh, n_hold), ge(&sel, n_hold));
    let dr = count_f(inp.draws.max(1));
    let (q_hold, q_sel) = (count_f(c_sh) / dr, count_f(c_sel) / dr);
    let (q_hold1, q_sel1) = (
        count_f(c_sh + 1) / (dr + 1.0),
        count_f(c_sel + 1) / (dr + 1.0),
    );
    let label = if r_list.len() < inp.need_r || n_fit < inp.need_fit {
        "BLIND"
    } else if n_hold >= 7 && n_hold >= 2 * n_worse && q_hold <= 0.025 && q_sel <= 0.025 {
        "PER-COIN-CARRIES"
    } else if n_hold >= 7 && n_hold >= 2 * n_worse {
        "PER-COIN-WITHIN-NOISE"
    } else if n_worse > n_hold {
        "PER-COIN-WORSE"
    } else if n_hold < 7 {
        "FIT-DOES-NOT-CARRY"
    } else {
        "NOT-SHOWN"
    };
    // ------------------------------------------------------------------ files
    let mut t = String::from("sym,pick,label,parts_hold,parts_worse,n_aff_test,S_dd_pct_mean,pick_dd_pct_mean,S_net_pct_mean,pick_net_pct_mean,AP,AP_label,cstar_label,eligible_options\n");
    let mut refused = String::from("sym,option,window_D_ms,entry_ms\n");
    for c in &r_list {
        let (Some(po), cs) = (c.pick, cstar) else {
            continue;
        };
        let (lb, h, w, na) =
            lab.get(&(c.sym.clone(), po))
                .copied()
                .unwrap_or((Lab::Empty, 0, 0, 0));
        let mut dd_s = Vec::new();
        let mut dd_o = Vec::new();
        let mut net_s = Vec::new();
        let mut net_o = Vec::new();
        let mut aff: BTreeSet<String> = BTreeSet::new();
        for p in &test.parts {
            if let Some(r) = test.rec(p, &c.sym, po) {
                dd_s.push(r.dd_s / r.cap * 100.0);
                dd_o.push(r.dd_o / r.cap * 100.0);
                net_s.push(r.net_s / r.cap * 100.0);
                net_o.push(r.net_o / r.cap * 100.0);
                aff.extend(r.aff.iter().cloned());
            }
        }
        for a in &aff {
            let (d, e) = a.split_once(':').unwrap_or((a.as_str(), ""));
            let _ = writeln!(
                refused,
                "{},{},{},{}",
                c.sym,
                OPTION_NAMES.get(po).copied().unwrap_or("?"),
                d,
                e
            );
        }
        let apn =
            c.ap.and_then(|o| OPTION_NAMES.get(o))
                .copied()
                .unwrap_or("off");
        let _ = writeln!(
            t,
            "{},{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{},{},{},{}",
            c.sym,
            OPTION_NAMES.get(po).copied().unwrap_or("?"),
            lb.name(),
            h,
            w,
            na,
            mean(&dd_s),
            mean(&dd_o),
            mean(&net_s),
            mean(&net_o),
            apn,
            c.ap.map_or("-", |o| l_of(&c.sym, o).name()),
            cs.map_or("-", |o| l_of(&c.sym, o).name()),
            c.eligible
                .iter()
                .filter_map(|&o| OPTION_NAMES.get(o).copied())
                .collect::<Vec<_>>()
                .join("/")
        );
    }
    fs::write(inp.out.join(format!("coin-table-{tm}.csv")), t)?;
    fs::write(inp.out.join(format!("refused-{tm}.csv")), refused)?;
    let mut nl = String::from("draw,kind,n_hold\n");
    for (d, (a, b)) in sh.iter().zip(&sel).enumerate() {
        let _ = writeln!(nl, "{d},SH,{a}");
        let _ = writeln!(nl, "{d},SEL,{b}");
    }
    fs::write(inp.out.join(format!("null-{tm}.csv")), nl)?;
    let (e1, e24, e5) = (
        r_list.iter().filter(|c| c.n_eligible == 1).count(),
        r_list
            .iter()
            .filter(|c| (2..=4).contains(&c.n_eligible))
            .count(),
        r_list.iter().filter(|c| c.n_eligible >= 5).count(),
    );
    let mut md = String::new();
    let _ = writeln!(
        md,
        "# per-coin labels, test month {tm} (fit months: {})\n",
        inp.fit
            .iter()
            .map(|x| x.0.clone())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(md, "- label: **{label}**");
    let _ = writeln!(md, "- n_fit (rule (i) and (ii)) = {n_fit} (bar {}), |R| = {} (bar {}), n_hold = {n_hold}, n_worse = {n_worse}", inp.need_fit, r_list.len(), inp.need_r);
    let _ = writeln!(md, "- q_hold = {q_hold:.3} (plus-one {q_hold1:.3}), q_sel = {q_sel:.3} (plus-one {q_sel1:.3}), {} draws each; SH median {:.0}, SEL median {:.0}", inp.draws, median(&mut sh.iter().map(|&x| count_f(x)).collect::<Vec<_>>()), median(&mut sel.iter().map(|&x| count_f(x)).collect::<Vec<_>>()));
    let _ = writeln!(
        md,
        "- coins of R by number of eligible options (G6): 1: {e1}, 2 – 4: {e24}, >= 5: {e5}"
    );
    let _ = writeln!(md, "- AP (the opposite): n_hold = {n_hold_ap}, n_worse = {n_worse_ap}; c* = {} : n_hold = {n_hold_c}, n_worse = {n_worse_c}", cstar.and_then(|o| OPTION_NAMES.get(o)).copied().unwrap_or("off"));
    fs::write(inp.out.join(format!("labels-{tm}.md")), md)?;
    println!(
        "{{\"cmd\":\"percoin fit\",\"test\":\"{tm}\",\"n_fit\":{n_fit},\"R\":{},\"n_hold\":{n_hold},\"n_worse\":{n_worse},\"q_hold\":{q_hold},\"q_sel\":{q_sel},\"label\":\"{label}\"}}",
        r_list.len()
    );
    Ok(())
}

/// c*: the one option chosen on the fit parts by the part-level thesis count (PS-1420 rule A), over the 16 gate and cut options; ties: the lower mean worst-coin dd, then the grid order; 0 counts -> None (off).
fn one_config(inp: &FitInput, fit: &[Month]) -> Option<usize> {
    let _ = inp;
    let mut score = vec![(0usize, 0.0f64); NOPT];
    for m in fit {
        for p in &m.parts {
            let coins: Vec<(String, &Rec)> = m
                .by
                .iter()
                .filter(|(k, _)| &k.0 == p)
                .filter_map(|(k, v)| v.first().and_then(Option::as_ref).map(|r| (k.1.clone(), r)))
                .filter(|(_, r)| r.cap > 0.0)
                .collect();
            let worst = |ex: bool, pick: &dyn Fn(&str, &Rec) -> f64| -> f64 {
                coins
                    .iter()
                    .filter(|(s, _)| !(ex && s == "UAIUSDT"))
                    .map(|(s, r)| pick(s, r) / r.cap * 100.0)
                    .fold(0.0, f64::max)
            };
            let money = |ex: bool, pick: &dyn Fn(&str, &Rec) -> f64| -> f64 {
                coins
                    .iter()
                    .filter(|(s, _)| !(ex && s == "UAIUSDT"))
                    .map(|(s, r)| pick(s, r))
                    .sum()
            };
            let (ws_all, ws_ex) = (worst(false, &|_, r| r.dd_s), worst(true, &|_, r| r.dd_s));
            let (ms_all, ms_ex) = (money(false, &|_, r| r.net_s), money(true, &|_, r| r.net_s));
            for oi in 0..N1 {
                let d = |s: &str, r: &Rec| m.rec(p, s, oi).map_or(r.dd_s, |x| x.dd_o);
                let n = |s: &str, r: &Rec| m.rec(p, s, oi).map_or(r.net_s, |x| x.net_o);
                let (wo_all, wo_ex) = (worst(false, &d), worst(true, &d));
                let (mo_all, mo_ex) = (money(false, &n), money(true, &n));
                let ok = |a: f64, b: f64| if b > 0.0 { a >= 0.9 * b } else { a >= b };
                if wo_all < ws_all && wo_ex < ws_ex && ok(mo_all, ms_all) && ok(mo_ex, ms_ex) {
                    if let Some(sc) = score.get_mut(oi) {
                        sc.0 += 1;
                    }
                }
                if let Some(sc) = score.get_mut(oi) {
                    sc.1 += wo_all;
                }
            }
        }
    }
    let mut best: Option<usize> = None;
    for (oi, sc) in score.iter().enumerate().take(N1) {
        if sc.0 == 0 {
            continue;
        }
        let better = best
            .and_then(|b| score.get(b))
            .is_none_or(|b| sc.0 > b.0 || (sc.0 == b.0 && sc.1 < b.1));
        if better {
            best = Some(oi);
        }
    }
    best
}

/// The capital coins of a `capitals.csv`: the coins with a capital above zero (the rule of `read_b_capitals`).
pub fn read_cap_coins(path: &Path) -> Result<BTreeSet<String>> {
    Ok(read_b_capitals(path)?.into_keys().collect())
}
