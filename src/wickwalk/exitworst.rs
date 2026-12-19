//! TK-1125 exit T1, the worst-mark split of the tape read (`alpha-wick exitworst`, critic AMEND of README § 6.8, В-345): from the rows of `exittape` (`exittape-rows.tsv`), the stored `exitt1.csv` and `exitt1-coins.tsv` it cuts the
//! tape gain of T1 over the base per part (month × choice) and margin: without the positions whose worst mark on the tape is below −(lots × 500 `$`) (the set S, group rows and control rows), without their coins, without QUSDT;
//! lists the unique positions of S; and writes the month tables of README § 6.9 (this module and nothing else computes them, Python only runs the reader).
//!
//! The gain of one row over the base is `corrected_usd − walker_usd` (T1 on the tape minus the base's own close of the same lots); control rows (no group) are unchanged by the tape read. The coin cut of a coin is its cached
//! change (`exitt1-coins.tsv`) plus the `delta_usd` of its group rows (as the coin cut of README § 6.8). The sd of the R1′ draws is the model `(p95 − p5) / 3.29` of the stored table.

use super::exitr1p::{load_csv, num};
use super::kernel::POS;
use super::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

type Rec = HashMap<String, String>;

const Q: &str = "QUSDT";

fn st<'a>(r: &'a Rec, k: &str) -> &'a str {
    r.get(k).map_or("", String::as_str)
}

/// One row of `exittape-rows.tsv`, the fields the split needs.
struct Row {
    part: String,
    m: String,
    sym: String,
    side: String,
    t_close: String,
    avg_in: String,
    n_open: String,
    groups: String,
    floor: String,
    kind: String,
    t_end: String,
    mae: f64,
    delta: f64,
    corr: f64,
    walker: f64,
}

impl Row {
    fn of(r: &Rec) -> Row {
        let f = |k: &str| st(r, k).to_string();
        let mae = if st(r, "real_mae_usd") == "NA" {
            0.0
        } else {
            num(r, "real_mae_usd")
        };
        Row {
            part: f("part"),
            m: f("m"),
            sym: f("sym"),
            side: f("side"),
            t_close: f("t_close"),
            avg_in: f("avg_in"),
            n_open: f("n_open"),
            groups: f("groups"),
            floor: f("floor"),
            kind: f("kind"),
            t_end: f("real_t_end"),
            mae,
            delta: num(r, "delta_usd"),
            corr: num(r, "corrected_usd"),
            walker: num(r, "walker_usd"),
        }
    }
    fn lots(&self) -> usize {
        self.n_open.parse().unwrap_or(0)
    }
    fn notional(&self) -> f64 {
        f64_from_usize(self.lots()) * POS
    }
    fn month(&self) -> char {
        self.part.chars().next().unwrap_or('?')
    }
    fn contrib(&self) -> f64 {
        self.corr - self.walker
    }
    fn is_group(&self) -> bool {
        self.groups != "ctrl"
    }
}

/// The cut of one part and margin.
struct Res {
    part: String,
    m: String,
    c: f64,
    tape: f64,
    wp: f64,
    wc: f64,
    wq: f64,
    n: usize,
    mean: f64,
    sd: f64,
}

type Key3 = (String, String, String);

fn month_pairs(res: &[Res], mon: char, m: &str) -> Vec<usize> {
    res.iter()
        .enumerate()
        .filter(|(_, r)| r.part.starts_with(mon) && r.m == m)
        .map(|(i, _)| i)
        .collect()
}

/// The unique position of a row: (month, sym, side, t_close, avg_in, lots).
fn pos_key(r: &Row) -> (char, String, String, String, String, String) {
    (
        r.month(),
        r.sym.clone(),
        r.side.clone(),
        r.t_close.clone(),
        r.avg_in.clone(),
        r.n_open.clone(),
    )
}

/// The reader: writes `worst-split.tsv`, `worst-positions.tsv`, `worst-split.md` in `out` and `exitr1p-tables.md` in `f4c_out` (the redrawn R1′ tables of `exitr1p` in `f4c`, the drawdown profile `exitmae.tsv`).
pub fn run_exitworst(
    rows_p: &Path,
    t1_p: &Path,
    coins_p: &Path,
    f4c: &Path,
    mae_p: &Path,
    out: &Path,
    f4c_out: &Path,
) -> Result<()> {
    fs::create_dir_all(out)?;
    fs::create_dir_all(f4c_out)?;
    let rows: Vec<Row> = load_csv(rows_p)?.iter().map(Row::of).collect();
    let t1 = load_csv(t1_p)?;
    let mut cached: HashMap<Key3, f64> = HashMap::new();
    for r in load_csv(coins_p)? {
        *cached
            .entry((
                st(&r, "part").to_string(),
                st(&r, "m").to_string(),
                st(&r, "coin").to_string(),
            ))
            .or_insert(0.0) += num(&r, "change_usd");
    }
    let mut delta: HashMap<Key3, f64> = HashMap::new();
    let mut dkeys: Vec<Key3> = Vec::new();
    for r in rows.iter().filter(|r| r.is_group()) {
        let k = (r.part.clone(), r.m.clone(), r.sym.clone());
        if !delta.contains_key(&k) {
            dkeys.push(k.clone());
        }
        *delta.entry(k).or_insert(0.0) += r.delta;
    }
    let s_rows: Vec<&Row> = rows.iter().filter(|r| r.mae < -r.notional()).collect();
    let sg_rows: Vec<&Row> = s_rows.iter().copied().filter(|r| r.is_group()).collect();
    let coin_set = |mon: char| -> BTreeSet<&str> {
        s_rows
            .iter()
            .filter(|r| r.month() == mon)
            .map(|r| r.sym.as_str())
            .collect()
    };
    let tape_coin = |p: &str, m: &str, c: &str| -> f64 {
        let k = (p.to_string(), m.to_string(), c.to_string());
        cached.get(&k).copied().unwrap_or(0.0) + delta.get(&k).copied().unwrap_or(0.0)
    };
    let sum_of = |rs: &[&Row], p: &str, m: &str| -> f64 {
        rs.iter()
            .filter(|r| r.part == p && r.m == m)
            .fold(0.0, |a, r| a + r.contrib())
    };
    let mut keys: Vec<(String, String)> = t1
        .iter()
        .map(|r| (st(r, "part").to_string(), st(r, "m").to_string()))
        .collect();
    keys.sort();
    let t1m: HashMap<(String, String), &Rec> = t1
        .iter()
        .map(|r| ((st(r, "part").to_string(), st(r, "m").to_string()), r))
        .collect();
    let mut res: Vec<Res> = Vec::new();
    let mut tsv = String::from("part\tm\tcached_gain\ttape_gain\ttape_wo_positions\ttape_wo_group_positions\ttape_wo_coins\ttape_wo_QUSDT\tn_rows_beyond\tr1p_mean\tr1p_sd_model\n");
    for (p, m) in &keys {
        let Some(r) = t1m.get(&(p.clone(), m.clone())) else {
            continue;
        };
        let c = num(r, "change_usd");
        let dsum = dkeys
            .iter()
            .filter(|k| &k.0 == p && &k.1 == m)
            .fold(0.0, |a, k| a + delta.get(k).copied().unwrap_or(0.0));
        let tape = c + dsum;
        let n = s_rows.iter().filter(|x| &x.part == p && &x.m == m).count();
        let wo_pos = tape - sum_of(&s_rows, p, m);
        let wo_grp = tape - sum_of(&sg_rows, p, m);
        let mon = p.chars().next().unwrap_or('?');
        let wo_coin = tape
            - coin_set(mon)
                .iter()
                .fold(0.0, |a, s| a + tape_coin(p, m, s));
        let wo_q = tape - tape_coin(p, m, Q);
        let mean = num(r, "r1p_mean");
        let sd = (num(r, "r1p_p95") - num(r, "r1p_p5")) / 3.29;
        let _ = writeln!(
            tsv,
            "{p}\t{m}\t{c:+.2}\t{tape:+.2}\t{wo_pos:+.2}\t{wo_grp:+.2}\t{wo_coin:+.2}\t{wo_q:+.2}\t{n}\t{mean:+.2}\t{sd:.1}"
        );
        res.push(Res {
            part: p.clone(),
            m: m.clone(),
            c,
            tape,
            wp: wo_pos,
            wc: wo_coin,
            wq: wo_q,
            n,
            mean,
            sd,
        });
    }
    fs::write(out.join("worst-split.tsv"), tsv)?;
    // the unique positions of S, in the order of the first row, sorted by (coin, t_close)
    let mut uni: Vec<((char, String, String, String, String, String), Vec<&Row>)> = Vec::new();
    for r in &s_rows {
        let k = pos_key(r);
        match uni.iter().position(|(kk, _)| *kk == k) {
            Some(i) => {
                if let Some(e) = uni.get_mut(i) {
                    e.1.push(r);
                }
            }
            None => uni.push((k, vec![r])),
        }
    }
    uni.sort_by_key(|(k, _)| (k.1.clone(), k.3.parse::<i64>().unwrap_or(0)));
    let mut ptsv = String::from("month\tsym\tside\tlots\tnotional_usd\tavg_in\tt_close\tgroups\tparts\tmargins\tkind\treal_t_end\tto_fill_min\tworst_mark_usd\tworst_pct_of_notional\tfloor\n");
    for (k, rs) in &uni {
        let Some(worst) = rs.iter().copied().min_by(|a, b| a.mae.total_cmp(&b.mae)) else {
            continue;
        };
        let lots = worst.lots();
        let notional = f64_from_usize(lots) * POS;
        let hold = if worst.t_end == "NA" {
            f64::NAN
        } else {
            f64_from_i64(worst.t_end.parse::<i64>().unwrap_or(0) - k.3.parse::<i64>().unwrap_or(0))
                / 60000.0
        };
        let groups: BTreeSet<&str> = rs.iter().flat_map(|r| r.groups.split('+')).collect();
        let parts: BTreeSet<&str> = rs.iter().map(|r| r.part.as_str()).collect();
        let mut margins: Vec<i64> = rs
            .iter()
            .map(|r| r.m.parse::<i64>().unwrap_or(0))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        margins.sort_unstable();
        let side = if k.2.parse::<f64>().unwrap_or(0.0) > 0.0 {
            "long"
        } else {
            "short"
        };
        let _ = writeln!(
            ptsv,
            "{}\t{}\t{side}\t{lots}\t{notional:.0}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{hold:.1}\t{:.2}\t{:.0}\t{}",
            k.0,
            k.1,
            k.4,
            k.3,
            groups.into_iter().collect::<Vec<_>>().join("+"),
            parts.len(),
            margins
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(","),
            worst.kind,
            worst.t_end,
            worst.mae,
            100.0 * worst.mae / notional,
            worst.floor,
        );
    }
    fs::write(out.join("worst-positions.tsv"), ptsv)?;
    // the month tables of README § 6.9
    let mut md: Vec<String> = Vec::new();
    for mon in ['A', 'B'] {
        let nuniq = uni.iter().filter(|(k, _)| k.0 == mon).count();
        md.push(format!("**{mon}: tape gain over the base per choice, `$` (8 choices; positions beyond their notional: {nuniq} unique)**\n"));
        md.push("| choice | m | tape gain | without the positions beyond their notional | without their coins | without QUSDT | rows beyond |".to_string());
        md.push("|---|---|---|---|---|---|---|".to_string());
        let mut sel: Vec<&Res> = res.iter().filter(|r| r.part.starts_with(mon)).collect();
        sel.sort_by_key(|r| (r.part.clone(), r.m.parse::<i64>().unwrap_or(0)));
        for v in sel {
            md.push(format!(
                "| {} | {} | {:+.0} | {:+.0} | {:+.0} | {:+.0} | {} |",
                v.part.split_once('-').map_or("", |x| x.1),
                v.m,
                v.tape,
                v.wp,
                v.wc,
                v.wq,
                v.n
            ));
        }
        md.push(String::new());
    }
    md.push("**Per choice, mean of the 8 choices (`$`; the sd is a model: (p95 - p5) / 3.29 of the stored R1' draws, mean of the 8)**\n".to_string());
    md.push("| month | m | base's own gain model: cached | tape gain | without positions beyond their notional | without their coins | without QUSDT | R1' mean | tape - R1' mean | R1' sd | choices > 0: tape / wo positions / wo coins / wo QUSDT |".to_string());
    md.push("|---|---|---|---|---|---|---|---|---|---|---|".to_string());
    for mon in ['A', 'B'] {
        for m in ["0", "5", "10"] {
            let ks = month_pairs(&res, mon, m);
            let n = f64_from_usize(ks.len());
            let g = |f: &dyn Fn(&Res) -> f64| -> f64 {
                ks.iter()
                    .filter_map(|&i| res.get(i))
                    .fold(0.0, |a, r| a + f(r))
                    / n
            };
            let cnt = |f: &dyn Fn(&Res) -> f64| -> usize {
                ks.iter()
                    .filter_map(|&i| res.get(i))
                    .filter(|r| f(r) > 0.0)
                    .count()
            };
            let tape = g(&|r| r.tape);
            let mean = g(&|r| r.mean);
            md.push(format!(
                "| {mon} | {m} | {:+.0} | {:+.0} | {:+.0} | {:+.0} | {:+.0} | {:+.0} | {:+.0} | {:.0} | {} / {} / {} / {} of {} |",
                g(&|r| r.c),
                tape,
                g(&|r| r.wp),
                g(&|r| r.wc),
                g(&|r| r.wq),
                mean,
                tape - mean,
                g(&|r| r.sd),
                cnt(&|r| r.tape),
                cnt(&|r| r.wp),
                cnt(&|r| r.wc),
                cnt(&|r| r.wq),
                ks.len()
            ));
        }
    }
    md.push(String::new());
    md.push("| month | m | 8-choice sum: tape | wo positions | wo coins | wo QUSDT | rows beyond (group rows, control rows) | critic's group-only carried leg: all -> beyond rows -> the rest |".to_string());
    md.push("|---|---|---|---|---|---|---|---|".to_string());
    for mon in ['A', 'B'] {
        for m in ["0", "5", "10"] {
            let ks = month_pairs(&res, mon, m);
            let sm = |f: &dyn Fn(&Res) -> f64| -> f64 {
                ks.iter()
                    .filter_map(|&i| res.get(i))
                    .fold(0.0, |a, r| a + f(r))
            };
            let ng = sg_rows
                .iter()
                .filter(|r| r.month() == mon && r.m == m)
                .count();
            let nc = s_rows
                .iter()
                .filter(|r| r.month() == mon && r.m == m)
                .count()
                - ng;
            let allc = rows
                .iter()
                .filter(|r| r.is_group() && r.month() == mon && r.m == m)
                .fold(0.0, |a, r| a + r.contrib());
            let sgc = sg_rows
                .iter()
                .filter(|r| r.month() == mon && r.m == m)
                .fold(0.0, |a, r| a + r.contrib());
            md.push(format!(
                "| {mon} | {m} | {:+.0} | {:+.0} | {:+.0} | {:+.0} | {ng}, {nc} | {allc:+.0} -> {sgc:+.0} -> {:+.0} |",
                sm(&|r| r.tape),
                sm(&|r| r.wp),
                sm(&|r| r.wc),
                sm(&|r| r.wq),
                allc - sgc
            ));
        }
    }
    fs::write(out.join("worst-split.md"), md.join("\n") + "\n")?;
    f4c_tables(&res, f4c, mae_p, f4c_out)
}

/// The tables of README § 6.9 «Fourth» and «Third» from the redrawn R1′ (`exitr1p-*.tsv`) and the drawdown profile.
fn f4c_tables(res: &[Res], f4c: &Path, mae_p: &Path, f4c_out: &Path) -> Result<()> {
    let z = load_csv(&f4c.join("exitr1p-z.tsv"))?;
    let parts = load_csv(&f4c.join("exitr1p-parts.tsv"))?;
    let car = load_csv(&f4c.join("exitr1p-carried.tsv"))?;
    let mae = load_csv(mae_p).with_context(|| format!("read {}", mae_p.display()))?;
    // the tape gain as the split table prints it (two decimals)
    let split: HashMap<(String, String), f64> = res
        .iter()
        .map(|r| {
            (
                (r.part.clone(), r.m.clone()),
                format!("{:+.2}", r.tape).parse::<f64>().unwrap_or(f64::NAN),
            )
        })
        .collect();
    let mut md: Vec<String> = Vec::new();
    md.push("| choice | m | z cached (bar) | z tape T1 against R1′ cache | z tape T1 against R1′ tape | bar on the R1′ tape | z needed for the bar (× of the z) | above |".to_string());
    md.push("|---|---|---|---|---|---|---|---|".to_string());
    for r in &z {
        md.push(format!(
            "| {} | {} | {:.2} ({:.2}) | {:.2} | {:.2} | {:.2} | ×{:.2} | {} |",
            st(r, "choice"),
            st(r, "m"),
            num(r, "z_cache"),
            num(r, "bar_cache"),
            num(r, "z_t1tape_r1pcache"),
            num(r, "z_t1tape_r1ptape"),
            num(r, "bar_tape"),
            num(r, "needs_factor"),
            st(r, "above_t1tape_r1ptape")
        ));
    }
    md.push(String::new());
    md.push("| month | m | R1′ mean per choice, cache → tape `$` (mean of 8) | R1′ sd per choice, cache → tape (model of the draws) | T1 tape gain per choice `$` | T1 tape gain − R1′ cache mean | T1 tape gain − R1′ tape mean |".to_string());
    md.push("|---|---|---|---|---|---|---|".to_string());
    for mon in ['A', 'B'] {
        for m in ["0", "5", "10"] {
            let ps: Vec<&Rec> = parts
                .iter()
                .filter(|p| st(p, "part").starts_with(mon) && st(p, "m") == m)
                .collect();
            let n = f64_from_usize(ps.len());
            let avg = |f: &dyn Fn(&Rec) -> f64| ps.iter().fold(0.0, |a, p| a + f(p)) / n;
            let sm = avg(&|p| num(p, "stock_mean"));
            let tm = avg(&|p| num(p, "tape_mean"));
            let sdc = avg(&|p| (num(p, "stock_p95") - num(p, "stock_p5")) / 3.29);
            let sdt = avg(&|p| (num(p, "tape_p95") - num(p, "tape_p5")) / 3.29);
            let g = avg(&|p| {
                split
                    .get(&(st(p, "part").to_string(), m.to_string()))
                    .copied()
                    .unwrap_or(0.0)
            });
            md.push(format!(
                "| {mon} | {m} | {sm:+.0} → {tm:+.0} | {sdc:.0} → {sdt:.0} | {g:+.0} | {:+.0} | {:+.0} |",
                g - sm,
                g - tm
            ));
        }
    }
    md.push(String::new());
    let tot: usize = car
        .iter()
        .map(|r| usize_from_f64(num(r, "carried_entries")))
        .sum();
    let chg: usize = car
        .iter()
        .map(|r| usize_from_f64(num(r, "entries_changed_over_0.5")))
        .sum();
    let miss = car.iter().filter(|r| num(r, "missing_days") > 0.0).count();
    let mis_e: usize = car
        .iter()
        .filter(|r| num(r, "missing_days") > 0.0)
        .map(|r| usize_from_f64(num(r, "carried_entries")))
        .sum();
    let ent: usize = car.iter().map(|r| usize_from_f64(num(r, "pool"))).sum();
    md.push(format!(
        "R1′ table entries read on the raw tape: {} touched positions (48 part × margin cells), {ent} entries, of them {tot} carried ({:.1} %), {chg} of the carried entries differ from the cache by more than 0.5 `$`; positions with a missing day file inside the span: {miss} ({mis_e} carried entries).",
        car.len(),
        100.0 * f64_from_usize(tot) / f64_from_usize(ent)
    ));
    md.push(String::new());
    md.push("| month | coin | side | lots | notional `$` | worst mark `$` (% of notional) | worst at (min after the base exit) | first beyond the notional (min) | minutes beyond the notional: total / longest run (prints) | largest adverse move in 1 / 2 / 5 / 10 / 60 min (% of the entry price) |".to_string());
    md.push("|---|---|---|---|---|---|---|---|---|---|".to_string());
    for r in &mae {
        let lots: usize = st(r, "lots").parse().unwrap_or(0);
        md.push(format!(
            "| {} | {} | {} | {lots} | {} | {:.0} ({} %) | {} | {} | {} / {} ({}) | {} / {} / {} / {} / {} |",
            st(r, "month"),
            st(r, "sym"),
            st(r, "side"),
            lots * 500,
            num(r, "worst_usd"),
            st(r, "worst_pct_notional"),
            st(r, "worst_after_min"),
            st(r, "first_beyond_after_min"),
            st(r, "beyond_total_min"),
            st(r, "beyond_longest_min"),
            st(r, "beyond_longest_prints"),
            st(r, "adv1m_pct"),
            st(r, "adv2m_pct"),
            st(r, "adv5m_pct"),
            st(r, "adv10m_pct"),
            st(r, "adv60m_pct")
        ));
    }
    fs::write(f4c_out.join("exitr1p-tables.md"), md.join("\n") + "\n")
        .map_err(|e| anyhow!("write exitr1p-tables.md: {e}"))
}
