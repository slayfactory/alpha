//! The tables (`report.md`) and the gate. Counts only.

use super::classes::{self, Blow, Fut};
use super::{read, Args, DAY_MS, SIEVE};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The gate of the note: falls, coins, the largest coin's share.
pub const GATE_FALLS: usize = 100;
pub const GATE_COINS: usize = 20;
pub const GATE_SHARE: f64 = 0.25;
const OUR_USD: f64 = 500.0;

/// Falls of one coin within 60 s of the first of them are one event.
pub fn events(blows: &[&Blow]) -> usize {
    let mut v: Vec<(&str, i8, i64)> = blows.iter().map(|b| (b.coin.as_str(), b.sd, b.t)).collect();
    v.sort_unstable();
    let mut n = 0;
    let mut head: Option<(&str, i8, i64)> = None;
    for x in v {
        if head.is_none_or(|h| h.0 != x.0 || h.1 != x.1 || x.2 - h.2 > 60_000) {
            head = Some(x);
            n += 1;
        }
    }
    n
}

fn by_key<K: Ord>(blows: &[&Blow], key: impl Fn(&Blow) -> K) -> BTreeMap<K, usize> {
    let mut out = BTreeMap::new();
    for b in blows {
        *out.entry(key(b)).or_insert(0) += 1;
    }
    out
}

fn share(n: usize, of: usize) -> String {
    #[allow(clippy::cast_precision_loss)]
    let x = if of == 0 {
        0.0
    } else {
        100.0 * n as f64 / of as f64
    };
    format!("{x:.0} %")
}

/// The largest groups, `name n (share)`.
fn top<K: Ord + std::fmt::Display>(blows: &[&Blow], n: usize, key: impl Fn(&Blow) -> K) -> String {
    let mut v: Vec<(K, usize)> = by_key(blows, key).into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.iter()
        .take(n)
        .map(|(k, c)| format!("{k} {c} ({})", share(*c, blows.len())))
        .collect::<Vec<_>>()
        .join(", ")
}

fn gate_row(out: &mut String, name: &str, v: &[&Blow]) -> Result<()> {
    let coins = by_key(v, |b| b.coin.clone());
    let biggest = coins.values().max().copied().unwrap_or(0);
    #[allow(clippy::cast_precision_loss)]
    let pass = v.len() >= GATE_FALLS
        && coins.len() >= GATE_COINS
        && (biggest as f64) <= GATE_SHARE * v.len() as f64;
    writeln!(
        out,
        "| {name} | {} | {} | {} | {} | {} |",
        v.len(),
        events(v),
        coins.len(),
        share(biggest, v.len()),
        if pass { "pass" } else { "below" }
    )?;
    Ok(())
}

fn month(day: i64) -> String {
    read::date(day).chars().take(7).collect()
}

fn way(sd: i8) -> &'static str {
    if sd > 0 {
        "fall"
    } else {
        "rise"
    }
}

fn turnover(usd: Option<f64>) -> &'static str {
    match usd {
        None => "5 no day before",
        Some(x) if x < 1e6 => "1 under 1 M$",
        Some(x) if x < 1e7 => "2 1-10 M$",
        Some(x) if x < 7e7 => "3 10-70 M$",
        Some(_) => "4 over 70 M$",
    }
}

/// A table of counts: rows by `row`, one column a way.
fn cross(
    out: &mut String,
    head: &str,
    blows: &[&Blow],
    row: impl Fn(&Blow) -> String,
) -> Result<()> {
    writeln!(out, "\n| {head} | falls | rises |\n|---|---|---|")?;
    let keys: BTreeSet<String> = blows.iter().map(|b| row(b)).collect();
    for k in keys {
        let n = |sd: i8| blows.iter().filter(|b| b.sd == sd && row(b) == k).count();
        writeln!(out, "| {k} | {} | {} |", n(1), n(-1))?;
    }
    Ok(())
}

fn quantiles(mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    [10usize, 25, 50, 75, 90]
        .iter()
        .map(|q| {
            let i = (v.len().saturating_sub(1)) * q / 100;
            format!("{:.0}", v.get(i).copied().unwrap_or(0.0))
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

/// One row: who blew with whom.
fn contract_row(out: &mut String, name: &str, v: &[&Blow]) -> Result<()> {
    let n = |f: &dyn Fn(Fut) -> bool| v.iter().filter(|b| f(b.fut)).count();
    let mut gaps: Vec<i64> = v
        .iter()
        .filter_map(|b| match b.fut {
            Fut::With(d) => Some(d),
            _ => None,
        })
        .collect();
    gaps.sort_unstable();
    writeln!(
        out,
        "| {name} | {} | {} | {} | {} | {} | {} | {} | {} |",
        v.len(),
        n(&|f| f == Fut::Own),
        n(&|f| f == Fut::NoContract),
        n(&|f| matches!(f, Fut::With(d) if d < 0)),
        n(&|f| matches!(f, Fut::With(d) if d > 0)),
        n(&|f| f == Fut::With(0)),
        n(&|f| f == Fut::Unseen),
        gaps.get(gaps.len() / 2)
            .map_or_else(|| "-".to_string(), i64::to_string)
    )?;
    Ok(())
}

fn reach_row(out: &mut String, name: &str, v: &[&Blow]) -> Result<()> {
    let n = |f: &dyn Fn(&Blow) -> bool| v.iter().filter(|b| f(b)).count();
    writeln!(
        out,
        "| {name} | {} | {} | {} | {} | {} |",
        v.len(),
        n(&|b| b.bounced),
        n(&|b| b.at > 0.0),
        n(&|b| b.at >= OUR_USD),
        n(&|b| b.beyond >= OUR_USD)
    )?;
    Ok(())
}

/// `n` of the items, drawn by a fixed seed.
fn drawn<T: Clone>(mut v: Vec<T>, n: usize) -> Vec<T> {
    let mut s = 0x1125_0563_u64;
    let len = v.len();
    for i in 0..n.min(len) {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let j = i + usize::try_from(s % (len - i) as u64).unwrap_or(0);
        v.swap(i, j);
    }
    v.truncate(n);
    v
}

/// The pairs that lost half their price or more over the window.
fn dying(a: &Args) -> Result<BTreeSet<String>> {
    let mut ends: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for r in read::tsv(&a.out.join("days.tsv"))? {
        let e = ends
            .entry(read::cell(&r, 0)?.to_string())
            .or_insert((read::num(&r, 12)?, 0.0));
        e.1 = read::num(&r, 8)?;
    }
    Ok(ends
        .into_iter()
        .filter(|(_, (a, b))| *b <= 0.5 * a)
        .map(|x| x.0)
        .collect())
}

/// The sieve's proof and the pairs that never move (stable pairs the lists missed).
fn sieve_proof(a: &Args, out: &mut String) -> Result<()> {
    let mut band = Vec::new();
    let mut five_in_band = 0usize;
    for r in read::tsv(&a.out.join("read.tsv"))? {
        let range: f64 = read::num(&r, 2)?;
        if range < SIEVE {
            let n: usize = read::num(&r, 4)?;
            five_in_band += n;
            if range >= 0.03 {
                band.push((
                    read::cell(&r, 0)?.to_string(),
                    read::date(read::num(&r, 1)?),
                    range,
                    read::num::<usize>(&r, 3)?,
                    n,
                ));
            }
        }
    }
    writeln!(out, "\n## The sieve\nPair-days below {SIEVE} whose prints were read, joined range 3 - 4.8 %: {}; 5 % blows on all pair-days below the sieve: **{five_in_band}**. Twenty drawn by a fixed seed:\n\n| pair | day | joined range | prints | 5 % blows |\n|---|---|---|---|---|", band.len())?;
    for x in drawn(band, 20) {
        writeln!(
            out,
            "| {} | {} | {:.2} % | {} | {} |",
            x.0,
            x.1,
            x.2 * 100.0,
            x.3,
            x.4
        )?;
    }
    let mut widest: BTreeMap<String, f64> = BTreeMap::new();
    for r in read::tsv(&a.out.join("days.tsv"))? {
        let e = widest.entry(read::cell(&r, 0)?.to_string()).or_default();
        *e = e.max(read::num(&r, 4)?);
    }
    let still: Vec<&str> = widest
        .iter()
        .filter(|x| *x.1 < 0.005)
        .map(|x| x.0.as_str())
        .collect();
    writeln!(out, "\nPairs whose joined range never reached 0.5 % (a stable pair the lists missed would be here): {}: {}", still.len(), still.join(", "))?;
    Ok(())
}

pub fn run(a: &Args) -> Result<()> {
    let all = classes::load(a)?;
    let five: Vec<&Blow> = all.blows.iter().filter(|b| b.level == 5).collect();
    let three: Vec<&Blow> = all.blows.iter().filter(|b| b.level == 3).collect();
    let pick = |f: &dyn Fn(&Blow) -> bool| -> Vec<&Blow> {
        five.iter().copied().filter(|b| f(b)).collect()
    };
    let gate = pick(&|b| b.sd > 0 && b.fine() && b.own() && b.usual());
    let mut o = String::from("# H-563: tables of the blind count (spot, 1 October - 18 December 2026)\n\n## The gate\n\n| own falls of 5 % | pair-falls | coin-events | coins | largest coin | 100 / 20 / 25 % |\n|---|---|---|---|---|---|\n");
    gate_row(
        &mut o,
        "**fine step, without listing hours and stale reference (the gate)**",
        &gate,
    )?;
    gate_row(
        &mut o,
        "fine step, with them",
        &pick(&|b| b.sd > 0 && b.fine() && b.own()),
    )?;
    gate_row(
        &mut o,
        "fine step, contract read and silent (no coin without a contract)",
        &pick(&|b| b.sd > 0 && b.fine() && b.fut == Fut::Own && b.usual()),
    )?;
    gate_row(
        &mut o,
        "fine step, no contract blow of 3 % either (not a shadow)",
        &pick(&|b| b.sd > 0 && b.fine() && b.own() && b.usual() && !b.shadow3),
    )?;
    gate_row(
        &mut o,
        "coarse step",
        &pick(&|b| b.sd > 0 && !b.fine() && b.own() && b.usual()),
    )?;
    gate_row(
        &mut o,
        "any step",
        &pick(&|b| b.sd > 0 && b.own() && b.usual()),
    )?;
    writeln!(
        o,
        "\nAll 5 % blows: {} ({} coin-events); 3 % blows: {} ({} falls, {} coin-events of falls).",
        five.len(),
        events(&five),
        three.len(),
        three.iter().filter(|b| b.sd > 0).count(),
        events(
            &three
                .iter()
                .copied()
                .filter(|b| b.sd > 0)
                .collect::<Vec<_>>()
        )
    )?;

    o.push_str("\n## 5 % blows\n");
    cross(&mut o, "month", &five, |b| month(b.day))?;
    cross(&mut o, "quote", &five, |b| b.quote.clone())?;
    cross(&mut o, "price step of the day before", &five, |b| {
        match b.step {
            None => "unknown".into(),
            Some(_) if b.fine() => "fine (under 0.01 %)".into(),
            Some(_) => "coarse".into(),
        }
    })?;
    cross(&mut o, "turnover of the pair the day before", &five, |b| {
        turnover(b.usd).into()
    })?;

    o.push_str("\n## The contract beside (60 s either side)\n\n| 5 % blows | n | contract silent | no contract | spot first | contract first | same ms | contract not seen | median spot - contract, ms |\n|---|---|---|---|---|---|---|---|---|\n");
    for sd in [1i8, -1] {
        for (name, fine) in [("fine", true), ("coarse", false)] {
            contract_row(
                &mut o,
                &format!("{} {name}", way(sd)),
                &pick(&|b| b.sd == sd && b.fine() == fine),
            )?;
        }
    }
    writeln!(
        o,
        "\nSame ticker, another coin by price: {}",
        if all.other_coin.is_empty() {
            "none".into()
        } else {
            all.other_coin.join(", ")
        }
    )?;

    o.push_str("\n## Inside the blow\n\n| 5 % blows | n | $ inside, p10 / 25 / 50 / 75 / 90 | one taker order | size p50, % |\n|---|---|---|---|---|\n");
    for (name, v) in [
        ("falls", pick(&|b| b.sd > 0)),
        ("rises", pick(&|b| b.sd < 0)),
        ("own fine falls (gate)", gate.clone()),
    ] {
        let mut moves: Vec<f64> = v.iter().map(|b| b.move_pct.abs()).collect();
        moves.sort_by(f64::total_cmp);
        writeln!(
            o,
            "| {name} | {} | {} | {} | {:.1} |",
            v.len(),
            quantiles(v.iter().map(|b| b.inside).collect()),
            share(v.iter().filter(|b| b.one_order).count(), v.len()),
            moves.get(moves.len() / 2).copied().unwrap_or(0.0)
        )?;
    }

    o.push_str("\n## Could a 500 $ limit at the extreme have been reached (60 s after the 2 % bounce)\n\n| 5 % blows | n | bounced 2 % | any $ at the extreme | 500 $ at or beyond | 500 $ strictly beyond |\n|---|---|---|---|---|---|\n");
    reach_row(&mut o, "falls", &pick(&|b| b.sd > 0))?;
    reach_row(&mut o, "rises", &pick(&|b| b.sd < 0))?;
    reach_row(&mut o, "own fine falls (gate)", &gate)?;
    reach_row(
        &mut o,
        "falls with a contract blow",
        &pick(&|b| b.sd > 0 && matches!(b.fut, Fut::With(_))),
    )?;

    o.push_str("\n## 3 % blows beside\n\n| way | n | coin-events | coins | fine step | own | own fine | 500 $ at or beyond, own fine |\n|---|---|---|---|---|---|---|---|\n");
    for sd in [1i8, -1] {
        let v: Vec<&Blow> = three.iter().copied().filter(|b| b.sd == sd).collect();
        let own: Vec<&Blow> = v
            .iter()
            .copied()
            .filter(|b| b.fine() && b.own() && b.usual())
            .collect();
        writeln!(
            o,
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            way(sd),
            v.len(),
            events(&v),
            by_key(&v, |b| b.coin.clone()).len(),
            v.iter().filter(|b| b.fine()).count(),
            v.iter().filter(|b| b.own()).count(),
            own.len(),
            own.iter().filter(|b| b.at >= OUR_USD).count()
        )?;
    }

    let falls = pick(&|b| b.sd > 0);
    let dead = dying(a)?;
    writeln!(o, "\n## Attack on the count\n")?;
    for (name, v) in [("all 5 % falls", &falls), ("own fine falls (gate)", &gate)] {
        writeln!(
            o,
            "- {name}, {}: top coins {}.",
            v.len(),
            top(v, 8, |b| b.coin.clone())
        )?;
        writeln!(
            o,
            "  - top days {}; days with any: {}.",
            top(v, 5, |b| read::date(b.day)),
            by_key(v, |b| b.day).len()
        )?;
        writeln!(
            o,
            "  - top hours {}.",
            top(v, 3, |b| format!(
                "{} {:02}h",
                read::date(b.day),
                b.t.rem_euclid(DAY_MS) / 3_600_000
            ))
        )?;
        writeln!(
            o,
            "  - on pairs that lost half their price or more in the window: {}.",
            v.iter().filter(|b| dead.contains(&b.sym)).count()
        )?;
        writeln!(
            o,
            "  - with a contract blow of 3 % within 60 s: {}.",
            v.iter().filter(|b| b.shadow3).count()
        )?;
    }
    writeln!(o, "- Listing hours (first 24 h): {} of 5 % blows ({} falls). Reference older than 60 s: {} ({} falls).",
        pick(&|b| b.listing).len(), pick(&|b| b.listing && b.sd > 0).len(), pick(&|b| b.stale).len(), pick(&|b| b.stale && b.sd > 0).len())?;
    let differ = five
        .iter()
        .filter(|b| {
            b.tick.is_some()
                && b.step.is_some()
                && b.tick.is_some_and(|t| t < classes::FINE) != b.fine()
        })
        .count();
    writeln!(o, "- Fine / coarse by the exchange's tick of today instead of the prints of the day before: {differ} of {} blows change side ({} have no tick today).",
        five.len(), five.iter().filter(|b| b.tick.is_none()).count())?;

    let other: Vec<Vec<String>> = read::tsv(&a.out.join("other.tsv"))?;
    o.push_str("\n## Other quotes (not counted)\n\n| quote | pairs | turnover of the window, M$ | pair-days without a $ rate |\n|---|---|---|---|\n");
    for r in &other {
        writeln!(
            o,
            "| {} | {} | {:.0} | {} |",
            read::cell(r, 0)?,
            read::cell(r, 1)?,
            read::num::<f64>(r, 2)? / 1e6,
            read::cell(r, 3)?
        )?;
    }

    o.push_str("\n## Fees against the stop (a quarter of a 5 % blow = 1.25 %)\n\n| | in + out, % | of the stop |\n|---|---|---|\n");
    for (name, fee) in [
        ("spot 0.1 % a side", 0.2),
        ("spot 0.075 % a side (BNB)", 0.15),
        ("futures 0.014 + 0.035 %", 0.049),
    ] {
        writeln!(o, "| {name} | {fee} | {:.1} % |", fee / 1.25 * 100.0)?;
    }
    sieve_proof(a, &mut o)?;
    writeln!(
        o,
        "\n## Archive checks\n```\n{}```",
        std::fs::read_to_string(a.out.join("checks.tsv"))?
    )?;
    std::fs::write(a.out.join("report.md"), &o)?;
    let mut list = String::from("symbol\tt\tmove_pct\tcontract\tat_usd\n");
    for b in &gate {
        writeln!(
            list,
            "{}\t{}\t{}\t{}\t{:.0}",
            b.sym,
            b.t,
            b.move_pct,
            if b.fut == Fut::Own { "silent" } else { "none" },
            b.at
        )?;
    }
    std::fs::write(a.out.join("gate_falls.tsv"), list)?;
    print!("{o}");
    Ok(())
}
