// The reader's granted lots (`hold-granted.tsv`), a row less live: whole, without 4 December, that day; bands by coin-days, 1.96 root of squares.
use std::collections::{BTreeMap, HashMap};
struct R { set: String, kind: String, coin: String, day: i64, usd: f64 }
fn main() {
    for f in [4, 5, 6] {
        let s = std::fs::read_to_string(format!("/data/tk1125/wait-engine/read/f{f}/tables/hold-granted.tsv")).unwrap(); let mut l = s.lines();
        let h: HashMap<&str, usize> = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x, i)).collect();
        let rows: Vec<R> = l.map(|x| { let z: Vec<&str> = x.split('\t').collect(); R { set: z[h["set"]].into(), kind: z[h["kind"]].into(), coin: z[h["coin"]].into(), day: z[h["t_in"]].parse::<i64>().unwrap() / 86_400_000, usd: z[h["usd"]].parse::<f64>().unwrap() / 4.0 } }).collect();
        let mut kinds: Vec<String> = rows.iter().filter(|r| r.set == "coarse" && r.kind != "live" && !r.kind.starts_with("step-")).map(|r| r.kind.clone()).collect(); kinds.sort(); kinds.dedup();
        for (set, step, base) in [("coarse", false, "coarse"), ("all", true, "all"), ("all", true, "fine")] { for k in &kinds { let k = if step { format!("step-{k}") } else { k.clone() }; print!("flight {f} | {set} {k} against live {base}");
            for (name, cut) in [("whole", 0), ("without 4 Dec", 1), ("4 Dec", 2)] { let mut d: BTreeMap<(&str, i64), f64> = BTreeMap::new(); let (mut a, mut b) = (0.0, 0.0);
                for r in rows.iter().filter(|r| cut == 0 || (r.day == 20_791) == (cut == 2)) { if r.set == set && r.kind == k { a += r.usd; *d.entry((&r.coin, r.day)).or_default() += r.usd } if r.set == base && r.kind == "live" { b += r.usd; *d.entry((&r.coin, r.day)).or_default() -= r.usd } }
                let w = 1.96 * d.values().map(|v| v * v).sum::<f64>().sqrt(); print!(" | {name} {a:.0} / {b:.0}, {:+.0} [{:+.0} .. {:+.0}]", a - b, a - b - w, a - b + w) } println!() } }
    }
}
