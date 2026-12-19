//! TK-1125 exit T1, the worst drawdown of a carried position in time (`alpha-wick exitmae`, owner words «видишь в сделке конкретный провал… за пару минут!», В-345): for each listed position, the raw prints from its base exit `t_from`
//! to the end of its walk `t_to` give the worst mark (when, how deep in % of the position's own notional), the first time the mark passes the whole notional, the minutes spent beyond it (total and the longest run, with the number of
//! prints in it), and the largest adverse move of the price inside a 1, 2, 5, 10 and 60 minute window (% of the average entry). No money is computed beyond the mark of the lots.

use super::exittape::read_span;
use super::kernel::POS;
use super::num::{f64_from_i64, f64_from_usize};
use anyhow::{anyhow, Context, Result};
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The windows of the adverse-move scan, ms.
pub const WINDOWS_MS: [i64; 5] = [60_000, 120_000, 300_000, 600_000, 3_600_000];

/// What the raw prints say about one position's drawdown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profile {
    pub n_prints: usize,
    /// the worst mark: time, price, `$` of the lots (≤ 0)
    pub worst: Option<(i64, f64, f64)>,
    /// first print whose mark is at or beyond the whole notional (ms)
    pub first_beyond: Option<i64>,
    /// minutes with the mark at or beyond the notional (each print holds until the next one, the last until `t_to`)
    pub under_min: f64,
    pub longest_under_min: f64,
    pub longest_under_prints: usize,
    /// per window: the largest adverse move, % of the average entry, and the prints (ms) it runs between
    pub adverse: Vec<(f64, i64, i64)>,
}

/// The largest adverse move `max (q_j − q_i)`, `i ≤ j`, `t_j − t_i ≤ w`, of `q = −sd · p`, in `$`-free price units, with the times of `i` and `j`.
pub fn max_adverse(sd: f64, t: &[i64], p: &[f64], w: i64) -> (f64, i64, i64) {
    let mut dq: VecDeque<(i64, f64)> = VecDeque::new();
    let mut best = (0.0f64, 0i64, 0i64);
    for (&tt, &pp) in t.iter().zip(p) {
        let q = -sd * pp;
        while dq.front().is_some_and(|&(ti, _)| tt - ti > w) {
            dq.pop_front();
        }
        if let Some(&(ti, qi)) = dq.front() {
            if q - qi > best.0 {
                best = (q - qi, ti, tt);
            }
        }
        while dq.back().is_some_and(|&(_, qb)| qb >= q) {
            dq.pop_back();
        }
        dq.push_back((tt, q));
    }
    best
}

/// The profile of a position (`sd` = +1 long / −1 short, `lots` of `POS` `$`, average entry `avg_in`) over the prints `t` / `p` (ascending) from `t_from` to `t_to`.
pub fn profile(
    sd: f64,
    avg_in: f64,
    lots: usize,
    t_from: i64,
    t_to: i64,
    t: &[i64],
    p: &[f64],
) -> Profile {
    let cost = f64_from_usize(lots) * POS;
    let a = t.partition_point(|&x| x < t_from);
    let b = t.partition_point(|&x| x <= t_to);
    let (ts, ps) = (t.get(a..b).unwrap_or(&[]), p.get(a..b).unwrap_or(&[]));
    let mut pr = Profile {
        n_prints: ts.len(),
        ..Profile::default()
    };
    let mark = |pp: f64| cost * sd * (pp - avg_in) / avg_in;
    let mut run: Option<(i64, usize)> = None;
    for (k, (&tt, &pp)) in ts.iter().zip(ps).enumerate() {
        let mk = mark(pp);
        if pr.worst.is_none_or(|(_, _, w)| mk < w) {
            pr.worst = Some((tt, pp, mk));
        }
        let next = ts.get(k + 1).copied().unwrap_or(t_to);
        if mk <= -cost {
            if pr.first_beyond.is_none() {
                pr.first_beyond = Some(tt);
            }
            pr.under_min += f64_from_i64((next - tt).max(0)) / 60_000.0;
            let r = run.get_or_insert((tt, 0));
            r.1 += 1;
            let len = f64_from_i64((next - r.0).max(0)) / 60_000.0;
            if len > pr.longest_under_min {
                pr.longest_under_min = len;
                pr.longest_under_prints = r.1;
            }
        } else {
            run = None;
        }
    }
    for w in WINDOWS_MS {
        let (d, ti, tj) = max_adverse(sd, ts, ps, w);
        pr.adverse.push((100.0 * d / avg_in, ti, tj));
    }
    pr
}

fn col(head: &[&str], name: &str) -> Result<usize> {
    head.iter()
        .position(|c| *c == name)
        .ok_or_else(|| anyhow!("no column {name}"))
}

/// The reader: the list of positions (`worst-positions.tsv`: month, sym, side, lots, avg_in, t_close, real_t_end), the tick store; writes `exitmae.tsv` in `out`.
pub fn run_exitmae(list: &Path, root: &Path, out: &Path) -> Result<()> {
    fs::create_dir_all(out)?;
    let text = fs::read_to_string(list).with_context(|| format!("read {}", list.display()))?;
    let mut lines = text.lines().filter(|l| !l.is_empty());
    let head_line = lines.next().ok_or_else(|| anyhow!("empty list"))?;
    let head: Vec<&str> = head_line.split('\t').collect();
    let (im, isym, iside, ilots, iavg, itc, ite) = (
        col(&head, "month")?,
        col(&head, "sym")?,
        col(&head, "side")?,
        col(&head, "lots")?,
        col(&head, "avg_in")?,
        col(&head, "t_close")?,
        col(&head, "real_t_end")?,
    );
    let mut tsv = String::from("month\tsym\tside\tlots\tavg_in\tt_from\tt_to\tn_prints\tworst_t\tworst_p\tworst_usd\tworst_pct_notional\tworst_after_min\tfirst_beyond_after_min\tbeyond_total_min\tbeyond_longest_min\tbeyond_longest_prints");
    for w in WINDOWS_MS {
        let m = w / 60_000;
        let _ = write!(tsv, "\tadv{m}m_pct\tadv{m}m_from\tadv{m}m_to");
    }
    tsv.push('\n');
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let g = |i: usize| f.get(i).copied().unwrap_or("");
        let sd = if g(iside) == "long" { 1.0 } else { -1.0 };
        let lots: usize = g(ilots).parse().unwrap_or(0);
        let avg: f64 = g(iavg).parse().unwrap_or(f64::NAN);
        let (t_from, t_to): (i64, i64) = (g(itc).parse().unwrap_or(0), g(ite).parse().unwrap_or(0));
        let (t, p, _) = read_span(root, g(isym), t_from, t_to + 1);
        let pr = profile(sd, avg, lots, t_from, t_to, &t, &p);
        let (wt, wp, wu) = pr.worst.unwrap_or((0, f64::NAN, f64::NAN));
        let cost = f64_from_usize(lots) * POS;
        let min = |ms: i64| f64_from_i64(ms - t_from) / 60_000.0;
        let _ = write!(
            tsv,
            "{}\t{}\t{}\t{lots}\t{avg:.8}\t{t_from}\t{t_to}\t{}\t{wt}\t{wp:.8}\t{wu:.2}\t{:.0}\t{:.1}\t{}\t{:.1}\t{:.1}\t{}",
            g(im),
            g(isym),
            g(iside),
            pr.n_prints,
            100.0 * wu / cost,
            min(wt),
            pr.first_beyond.map_or("NA".to_string(), |x| format!("{:.1}", min(x))),
            pr.under_min,
            pr.longest_under_min,
            pr.longest_under_prints,
        );
        for (pct, ti, tj) in &pr.adverse {
            let _ = write!(tsv, "\t{pct:.1}\t{ti}\t{tj}");
        }
        tsv.push('\n');
    }
    fs::write(out.join("exitmae.tsv"), tsv)?;
    Ok(())
}
