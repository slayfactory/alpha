//! TK-1125 per-coin protocol, step 0a: COUNTS ONLY of the stored S rows (no dd, no money is read or printed).
//! Per month (8 parts) and coin: the S fills of each part (rows of the S cell whose exit `how` is not -1), the end-of-tape taker closes (how 3),
//! and the same-side, same-price overlapping pairs of S fills inside one part (В-335). A standalone single-file Rust tool (std only), compiled with `rustc -O`.
//! usage: per_coin_step0a --month A --s NAME --part TAG,FILLS.tsv,RUNDIR (x8) --month B --s NAME --part ... ; the report is Markdown on stdout.
use std::collections::{BTreeMap, HashMap};
use std::fs;

struct PartIn {
    tag: String,
    fills: String,
    dir: String,
}
struct MonthIn {
    label: String,
    s: String,
    parts: Vec<PartIn>,
}
#[derive(Default)]
struct PartOut {
    fills: HashMap<String, usize>,
    how3: HashMap<String, usize>,
    same_px_pairs: usize,
    same_px_pairs_t0: Option<usize>,
    file_pairs_t0: Option<usize>, // the same count over EVERY fill of the fills file (the entry engine's ctrl-live ledger), exit = t_out0
    examples: Vec<String>,
    rows_s: usize,
    missing_join: usize,
    sample: String,
}

fn read_f64(path: &str, ncols: usize) -> Vec<Vec<f64>> {
    let b = fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(b.len() % (8 * ncols) == 0, "{path}: not whole rows");
    b.chunks_exact(8 * ncols)
        .map(|r| r.chunks_exact(8).map(|v| f64::from_le_bytes(v.try_into().unwrap())).collect())
        .collect()
}

fn key(coin: f64, d: f64, src: f64, ie: f64) -> [u64; 4] {
    [coin.to_bits(), d.to_bits(), src.to_bits(), ie.to_bits()]
}

fn part(p: &PartIn, s_name: &str) -> PartOut {
    let txt = fs::read_to_string(&p.fills).unwrap_or_else(|e| panic!("{}: {e}", p.fills));
    let mut lines = txt.lines();
    let first = lines.next().expect("fills: empty");
    assert!(first.starts_with("#meta"), "fills: no #meta line");
    let hdr: Vec<&str> = lines.next().expect("fills: no header").split('\t').collect();
    let ix = |n: &str| hdr.iter().position(|h| *h == n).unwrap_or_else(|| panic!("fills: no column {n}"));
    let (ic, isym, id, isrc, iie, isd, itin, ipin) = (ix("coin"), ix("sym"), ix("D"), ix("src"), ix("ie"), ix("sd"), ix("t_in"), ix("p_in"));
    let it0 = hdr.iter().position(|h| *h == "t_out0");
    // fill key -> (sym, side bits, t_in, p_in bits)
    // several rungs of one stack fill at the same print (same coin, D, src, ie): the key is NOT unique, so the rows are joined by occurrence (file order = row order within a cell)
    let mut fm: HashMap<[u64; 4], Vec<(String, u64, f64, u64, f64)>> = HashMap::new();
    for l in lines {
        if l.is_empty() {
            continue;
        }
        let f: Vec<&str> = l.split('\t').collect();
        let g = |i: usize| f[i].parse::<f64>().unwrap_or_else(|_| panic!("fills: bad number {}", f[i]));
        fm.entry(key(g(ic), g(id), g(isrc), g(iie))).or_default().push((f[isym].to_string(), g(isd).to_bits(), g(itin), g(ipin).to_bits(), it0.map(|i| g(i)).unwrap_or(f64::NAN)));
    }
    let cells = fs::read_to_string(format!("{}/cells.txt", p.dir)).expect("cells.txt");
    let s_idx = cells.lines().position(|c| c.trim() == s_name).unwrap_or_else(|| panic!("{}: cell {s_name} not in cells.txt", p.dir)) as f64;
    let rows = read_f64(&format!("{}/rows.f64", p.dir), 13);
    let mut o = PartOut::default();
    let mut iv: HashMap<(String, u64, u64), Vec<(f64, f64, f64)>> = HashMap::new();
    let mut seen: HashMap<[u64; 4], usize> = HashMap::new();
    for r in rows.iter().filter(|r| r[0] == s_idx) {
        o.rows_s += 1;
        let k = key(r[1], r[2], r[3], r[4]);
        let occ = seen.entry(k).or_default();
        let nth = *occ;
        *occ += 1;
        let how = r[8];
        match fm.get(&k).and_then(|v| v.get(nth)) {
            None => o.missing_join += 1,
            Some(_) if how == -1.0 => {} // a fill the ladder-off time drops: not an S fill (its place in the occurrence order is kept)
            Some((sym, sd, t_in, p_in, t0)) => {
                *o.fills.entry(sym.clone()).or_default() += 1;
                if how == 3.0 {
                    *o.how3.entry(sym.clone()).or_default() += 1;
                }
                if o.sample.is_empty() {
                    o.sample = format!("t_in {t_in}, exit time X1 {}", r[6]);
                }
                iv.entry((sym.clone(), *sd, *p_in)).or_default().push((*t_in, r[6], *t0));
            }
        }
    }
    for (k, v) in &fm {
        if seen.get(k).copied().unwrap_or(0) != v.len() {
            o.missing_join += 1; // a key whose rows and fills differ in number: the occurrence join is not safe
        }
    }
    if it0.is_some() {
        let mut all: HashMap<(String, u64, u64), Vec<(f64, f64)>> = HashMap::new();
        for v in fm.values() {
            for (sym, sd, t_in, p_in, t0) in v {
                all.entry((sym.clone(), *sd, *p_in)).or_default().push((*t_in, *t0));
            }
        }
        let mut n = 0usize;
        for (_, mut v) in all {
            v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            for j in 1..v.len() {
                for i in 0..j {
                    if v[j].0 < v[i].1 {
                        n += 1;
                    }
                }
            }
        }
        o.file_pairs_t0 = Some(n);
    }
    let mut t0pairs = 0usize;
    for ((sym, _, pb), mut v) in iv {
        v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for j in 1..v.len() {
            for i in 0..j {
                if v[j].0 < v[i].1 {
                    o.same_px_pairs += 1; // a later same-side fill at the same price while the earlier fill's stack (X1) is still open
                    if o.examples.len() < 3 {
                        o.examples.push(format!("{sym} p {} earlier t_in {} X1 {} t_out0 {} | later t_in {}", f64::from_bits(pb), v[i].0, v[i].1, v[i].2, v[j].0));
                    }
                }
                if v[j].0 < v[i].2 {
                    t0pairs += 1; // the same, with the entry engine's own exit time of the earlier fill (the ledger's clock)
                }
            }
        }
    }
    o.same_px_pairs_t0 = if it0.is_some() { Some(t0pairs) } else { None };
    o
}

fn median8(v: &[usize]) -> f64 {
    let mut s = v.to_vec();
    s.sort_unstable();
    (s[s.len() / 2 - 1] + s[s.len() / 2]) as f64 / 2.0
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut months: Vec<MonthIn> = vec![];
    let mut i = 0;
    while i < a.len() {
        match a[i].as_str() {
            "--month" => {
                months.push(MonthIn { label: a[i + 1].clone(), s: String::new(), parts: vec![] });
                i += 2;
            }
            "--s" => {
                months.last_mut().unwrap().s = a[i + 1].clone();
                i += 2;
            }
            "--part" => {
                let f: Vec<&str> = a[i + 1].split(',').collect();
                months.last_mut().unwrap().parts.push(PartIn { tag: f[0].into(), fills: f[1].into(), dir: f[2].into() });
                i += 2;
            }
            x => panic!("unknown argument {x}"),
        }
    }
    // per month: coin -> per-part fills, how3 per part
    let mut med: Vec<BTreeMap<String, (Vec<usize>, Vec<usize>)>> = vec![];
    println!("# TK-1125 per-coin step 0a: counts of the stored S rows (no dd, no money)\n");
    for m in &months {
        let outs: Vec<PartOut> = m.parts.iter().map(|p| part(p, &m.s)).collect();
        let n = outs.len();
        let mut coins: BTreeMap<String, (Vec<usize>, Vec<usize>)> = BTreeMap::new();
        for (pi, o) in outs.iter().enumerate() {
            for (sym, c) in &o.fills {
                coins.entry(sym.clone()).or_insert_with(|| (vec![0; n], vec![0; n])).0[pi] = *c;
            }
            for (sym, c) in &o.how3 {
                coins.entry(sym.clone()).or_insert_with(|| (vec![0; n], vec![0; n])).1[pi] = *c;
            }
        }
        println!("## Month {} (S cell `{}`, {} parts)\n", m.label, m.s, n);
        println!("| part | S fills | S cell rows | how-3 closes | same-price pairs, S rows (stack end X1) | same-price pairs, S rows (engine `t_out0`) | same-price pairs, all fills of the file (`t_out0`) | keys not joinable (rows removed by the ladder-off) | sample (units check) |\n|---|---|---|---|---|---|---|---|---|");
        let (mut tf, mut t3, mut tp) = (0, 0, 0);
        for (p, o) in m.parts.iter().zip(&outs) {
            let sf: usize = o.fills.values().sum();
            let s3: usize = o.how3.values().sum();
            tf += sf;
            t3 += s3;
            tp += o.same_px_pairs;
            println!("| {} | {} | {} | {} | {} | {} | {} | {} | {} |", p.tag, sf, o.rows_s, s3, o.same_px_pairs, o.same_px_pairs_t0.map(|v| v.to_string()).unwrap_or("n/a".into()), o.file_pairs_t0.map(|v| v.to_string()).unwrap_or("n/a".into()), o.missing_join, o.sample);
            for e in &o.examples {
                println!("<!-- example {}: {e} -->", p.tag);
            }
        }
        println!("| **total** | **{tf}** | | **{t3}** | **{tp}** | | | | |\n");
        let meds: Vec<(String, f64)> = coins.iter().map(|(s, (f, _))| (s.clone(), median8(f))).collect();
        let present = coins.len();
        let ge = |t: f64| meds.iter().filter(|(_, m)| *m >= t).count();
        let mut mv: Vec<f64> = meds.iter().map(|(_, m)| *m).collect();
        mv.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mean = mv.iter().sum::<f64>() / mv.len().max(1) as f64;
        let medn = if mv.is_empty() { 0.0 } else if mv.len() % 2 == 1 { mv[mv.len() / 2] } else { (mv[mv.len() / 2 - 1] + mv[mv.len() / 2]) / 2.0 };
        println!("Coins with ≥ 1 S fill in some part: **{present}**. Per-coin median over the 8 parts of S fills: mean {mean:.1}, median {medn:.1}, max {:.1}. Coins with median ≥ 15: **{}**, ≥ 12: {}, ≥ 10: {}, ≥ 8: {}, ≥ 5: **{}**, ≥ 1: {}.", mv.last().copied().unwrap_or(0.0), ge(15.0), ge(12.0), ge(10.0), ge(8.0), ge(5.0), ge(1.0));
        let bins = [(0.0, 5.0), (5.0, 15.0), (15.0, 25.0), (25.0, 50.0), (50.0, f64::INFINITY)];
        let names = ["< 5", "5 – 14.5", "15 – 24.5", "25 – 49.5", "≥ 50"];
        print!("Distribution of the median (coins): ");
        for (b, nm) in bins.iter().zip(names) {
            print!("{nm}: {}; ", meds.iter().filter(|(_, m)| *m >= b.0 && *m < b.1).count());
        }
        println!("\n");
        let any3: Vec<(&String, usize, usize)> = coins.iter().filter(|(_, (_, h))| h.iter().sum::<usize>() > 0).map(|(s, (f, h))| (s, h.iter().sum(), f.iter().sum())).collect();
        let share10 = any3.iter().filter(|(_, h, f)| *h as f64 >= 0.10 * *f as f64).count();
        println!("How-3 (end-of-tape taker) closes of S: **{t3}** of {tf} S fills over the parts; coins with ≥ 1: **{}**; coins with how-3 ≥ 10 % of their own S fills: **{share10}**.\n", any3.len());
        if !any3.is_empty() {
            let mut top = any3.clone();
            top.sort_by(|a, b| b.1.cmp(&a.1));
            print!("Top coins by how-3 closes over the parts (how-3 / S fills): ");
            for (s, h, f) in top.iter().take(12) {
                print!("{s} {h}/{f}; ");
            }
            println!("\n");
        }
        med.push(coins);
    }
    if months.len() == 2 {
        let m8 = |c: &BTreeMap<String, (Vec<usize>, Vec<usize>)>, s: &str| c.get(s).map(|(f, _)| median8(f)).unwrap_or(0.0);
        println!("## Directions: upper bounds from rule (i) alone (no dd, no money, no n_aff)\n");
        println!("| direction | rule (i) minimum M | fit month | test month | fitted by rule (i): median ≥ M in the fit month | of them with ≥ 1 S fill in the test month | of them with test median ≥ 5 (the readable bound of R) |\n|---|---|---|---|---|---|---|");
        for m_min in [15.0f64, 10.0] {
            for (fi, ti) in [(1usize, 0usize), (0, 1)] {
                let (fm, tm) = (&med[fi], &med[ti]);
                let fitted: Vec<&String> = fm.keys().filter(|s| m8(fm, s) >= m_min).collect();
                let in_test = fitted.iter().filter(|s| tm.contains_key(**s)).count();
                let r5 = fitted.iter().filter(|s| m8(tm, s) >= 5.0).count();
                println!("| {} → {} | {}{} | {} | {} | {} | {} | {} |", months[fi].label, months[ti].label, m_min, if m_min == 15.0 { " (as frozen)" } else { " (sensitivity only)" }, months[fi].label, months[ti].label, fitted.len(), in_test, r5);
            }
        }
        let both = med[0].keys().filter(|s| med[1].contains_key(*s)).count();
        println!("\nCoins with ≥ 1 S fill in both months: **{both}**.");
    }
}
