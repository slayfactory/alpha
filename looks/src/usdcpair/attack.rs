//! The attack on the gate's set and what was left out of the count, each with its cause.

use super::engine::{f, DS};
use super::report::{at, counts, gate_set, hour, pct, sorted, top, G};
use super::rows::day_of;
use super::{Coin, Contract};
use alpha::breakout::xgrid::xcols::date_of_day;
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub fn attack(s: &mut String, coins: &[Coin]) {
    let base = gate_set(coins, false);
    let all = base.len();
    let _ = writeln!(s, "\n## The attack on the gate's set ({all} gaps)\n");
    let count = |k: &dyn Fn(G) -> bool| base.iter().filter(|&&x| k(x)).count();
    let _ = writeln!(
        s,
        "- One aggTrades row only: {} ({} %).",
        count(&|x| x.1.rows == 1),
        pct(count(&|x| x.1.rows == 1), all)
    );
    let _ = writeln!(
        s,
        "- USDT range reached D/4 inside the 100 ms although its ends did not: {}.",
        count(&|x| x.1.range_hit)
    );
    let _ = writeln!(
        s,
        "- In the first 7 days after the USDC listing: {}.",
        count(&|(c, g)| g.t < c.onboard_ms + 7 * 86_400_000)
    );
    let _ = writeln!(
        s,
        "- The USDT contract had not printed for over 100 ms: {}; over 1 s: {}.",
        count(&|x| x.1.deep_age > 100),
        count(&|x| x.1.deep_age > 1_000)
    );
    let off = sorted(base.iter().map(|x| (x.1.sd - 1.0).abs() * 1e4).collect());
    let few = count(&|x| x.1.sd_n < 10);
    let _ = writeln!(s, "- Standing difference at these gaps, |sd - 1| bps: median {:.1}, worst tenth {:.1}, max {:.1}; under 10 samples in its 5 minutes: {few}.", at(&off, 50).unwrap_or(0.0), at(&off, 90).unwrap_or(0.0), at(&off, 100).unwrap_or(0.0));
    let days = counts(&base, |(_, g)| day_of(g.t));
    let mut list: Vec<(&i64, &usize)> = days.iter().collect();
    list.sort_by(|a, b| b.1.cmp(a.1));
    let shown: Vec<String> = list
        .iter()
        .take(5)
        .map(|(d, k)| format!("{} {k}", date_of_day(**d)))
        .collect();
    let _ = writeln!(
        s,
        "- Days with a gap: {} of 79; the top five: {}.",
        days.len(),
        shown.join(", ")
    );
    if let Some((h, k)) = top(&counts(&base, |(_, g)| hour(g.t))) {
        let in_it: Vec<G> = base.iter().copied().filter(|x| hour(x.1.t) == h).collect();
        let _ = writeln!(
            s,
            "- Top hour: {} {:02}:00 UTC, {k} gaps ({} %) on {} coins.",
            date_of_day(h.div_euclid(24)),
            h.rem_euclid(24),
            pct(k, all),
            counts(&in_it, |(c, _)| c.usdc.clone()).len()
        );
    }
    let minutes = counts(&base, |(_, g)| g.t.div_euclid(60_000));
    let _ = writeln!(
        s,
        "- Distinct minutes with a gap: {}; distinct coin-days: {}.",
        minutes.len(),
        counts(&base, |(c, g)| (c.usdc.clone(), day_of(g.t))).len()
    );
    let by = counts(&base, |(c, _)| c.usdc.clone());
    let mut list: Vec<(&String, &usize)> = by.iter().collect();
    list.sort_by(|a, b| b.1.cmp(a.1));
    let shown: Vec<String> = list
        .iter()
        .take(8)
        .map(|(c, k)| format!("{c} {k}"))
        .collect();
    let _ = writeln!(s, "- Top coins: {}.", shown.join(", "));
}

pub fn left_out(s: &mut String, contracts: &[Contract], coins: &[Coin]) {
    let _ = writeln!(s, "\n## Left out, each with its cause\n\n### Contracts\n");
    let mut causes: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for c in contracts {
        causes.entry(&c.cause).or_default().push(&c.usdc);
    }
    for (cause, list) in &causes {
        let _ = writeln!(
            s,
            "- {cause}: {} ({}).",
            list.len(),
            if *cause == "ok" {
                "counted".into()
            } else {
                list.join(", ")
            }
        );
    }
    let _ = writeln!(s, "\n### Coin-days (79 a kept contract; `coin_days.tsv`)\n");
    let mut days: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
    let mut off_tick = 0;
    for c in coins {
        for d in &c.days {
            let e = days.entry(d.cause).or_default();
            e.0 += 1;
            e.1 += d.usd;
            off_tick += d.off_tick;
        }
    }
    for (cause, (k, usd)) in &days {
        let _ = writeln!(
            s,
            "- {cause}: {k} coin-days, $ {:.0} million of USDC prints.",
            usd / 1e6
        );
    }
    let _ = writeln!(s, "- Prints whose price is no multiple of today's tickSize: {off_tick} (the step column is today's).");
    let total: u64 = coins.iter().map(|c| c.left.prints).sum();
    let no_usdt: u64 = coins.iter().map(|c| c.left.no_usdt_prints).sum();
    let no_sd: u64 = coins.iter().map(|c| c.left.no_sd_prints).sum();
    let sd_usd: f64 = coins.iter().map(|c| c.left.no_sd_usd).sum();
    let usd: f64 = coins.iter().map(|c| c.left.usd).sum();
    let share = |k: u64| {
        100.0 * f(i64::try_from(k).unwrap_or(0)) / f(i64::try_from(total.max(1)).unwrap_or(1))
    };
    let _ = writeln!(s, "\n### Prints\n\n- Fed to the count: {total} rows, $ {:.0} million.\n- No USDT print yet at their moment: {no_usdt}.\n- No sample of the standing difference in the 5 minutes before: {no_sd} rows ({:.3} %), $ {:.1} million ({:.3} %); the «carried» row of the gate reads them.", usd / 1e6, share(no_sd), sd_usd / 1e6, 100.0 * sd_usd / usd.max(1.0));
    for (i, d) in DS.iter().enumerate() {
        let k: u64 = coins.iter().filter_map(|c| c.left.early.get(i)).sum();
        let v: f64 = coins.iter().filter_map(|c| c.left.early_usd.get(i)).sum();
        let _ = writeln!(s, "- D = {} %: at D or farther after their gap had ended and before 10 s of quiet, in no gap: {k} rows, $ {v:.0}.", d * 100.0);
    }
}
