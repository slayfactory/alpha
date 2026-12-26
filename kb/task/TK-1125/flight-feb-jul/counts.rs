//! TK-1125, the flight curve on February - July: counts over the stored files. (1) lots with a charge (no walked exit) at every flight,
//! (2) when the lots of 4 ms live filled after the order's arrival, on February - July and on the seen days, (3) medians of stored
//! columns of those lots. The one 500 $ deposit a grid is `recheck::grant` again; its lots must equal the reader's `trades`.
//! No $ is computed: they are the reader's per-lot dump. Plain rustc, no crate:
//! `rustc --edition 2021 -O counts.rs && ./counts <flight dir> <new look dir> <seen look dir>`
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;

const DAY: i64 = 86_400_000;
const GRIDS: [u32; 4] = [0, 500, 250, 750];
const CELLS: [(&str, u32, u32); 9] = [
    ("live", 2, 3402), ("live", 4, 3404), ("live", 5, 3405), ("live", 6, 3406), ("live", 8, 3408),
    ("1s", 4, 4404), ("1s", 5, 4405), ("1s", 6, 4406), ("1s", 8, 4408),
];

type Row<'a> = HashMap<&'a str, &'a str>;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn table(text: &str) -> impl Iterator<Item = Row<'_>> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().expect("a head").split('\t').collect();
    lines.map(move |l| head.iter().copied().zip(l.split('\t')).collect())
}

fn int(r: &Row, k: &str) -> i64 {
    r[k].parse().unwrap_or_else(|_| panic!("{k}: {}", r[k]))
}

fn num(r: &Row, k: &str) -> f64 {
    r[k].parse().unwrap_or_else(|_| panic!("{k}: {}", r[k]))
}

#[derive(Clone)]
struct Order {
    t_blow: i64,
    t_order: i64,
    blow_pct: f64,
    max1s_pct: f64,
}

/// (phase, t_in, coin, job, sd): the deposit's own order first.
type Key = (u32, i64, String, String, String);

struct Lot {
    size: f64,
    t_out: i64,
    unknown: bool,
    p_in: f64,
}

struct Run {
    ticks: HashMap<(String, i64), f64>,
    vol: HashMap<(String, i64), f64>,
    orders: HashMap<(u32, Key), Order>,
    lots: HashMap<u32, BTreeMap<Key, Lot>>,
}

struct Taken<'a> {
    key: &'a Key,
    lot: &'a Lot,
    order: &'a Order,
    day: i64,
    fine: bool,
}

impl Run {
    fn new(sn: &str, walk: &str, look: &str) -> Run {
        let mut ticks = HashMap::new();
        for month in fs::read_dir(format!("{look}/ctx-db")).expect("ctx-db") {
            let path = month.expect("an entry").path().join("ticks.tsv");
            let Ok(text) = fs::read_to_string(&path) else { continue };
            for l in text.lines() {
                let c: Vec<&str> = l.split('\t').collect();
                if let [sym, day, step, ..] = c[..] {
                    if let (Ok(day), Ok(step)) = (day.parse(), step.parse()) {
                        ticks.insert((sym.to_string(), day), step);
                    }
                }
            }
        }
        let days = read(&format!("{look}/list/days.tsv"));
        let vol = table(&days).map(|r| ((r["sym"].to_string(), int(&r, "day")), num(&r, "usd"))).collect();
        let mut orders = HashMap::new();
        for g in GRIDS {
            let text = read(&format!("{sn}/p{g}/blow-orders.tsv"));
            for r in table(&text).filter(|r| r["gone"] == "filled") {
                let key = (int(&r, "phase") as u32, int(&r, "t_gone_ms"), r["coin"].to_string(), r["job"].to_string(), r["sd"].to_string());
                let order = Order {
                    t_blow: int(&r, "t_blow_ms"),
                    t_order: int(&r, "t_order_ms"),
                    blow_pct: num(&r, "blow_pct").abs(),
                    max1s_pct: num(&r, "max1s_pct").abs(),
                };
                orders.insert((int(&r, "cell") as u32, key), order);
            }
        }
        let mut lots: HashMap<u32, BTreeMap<Key, Lot>> = HashMap::new();
        let text = read(walk);
        for r in table(&text).filter(|r| r["coin"] != "LYNUSDT") {
            let key = (int(&r, "phase") as u32, int(&r, "t_in_ms"), r["coin"].to_string(), r["job"].to_string(), r["sd"].to_string());
            let unknown = !matches!(r["status"], "walked" | "maker" | "zero_leg");
            let (size, t_out, p_in) = (num(&r, "notional_usd"), int(&r, "t_out_ms"), num(&r, "p_in"));
            let lot = lots.entry(int(&r, "cell") as u32).or_default().entry(key).or_insert(Lot { size: 0.0, t_out, unknown: false, p_in });
            lot.size += size;
            lot.t_out = lot.t_out.max(t_out);
            lot.unknown |= unknown;
        }
        Run { ticks, vol, orders, lots }
    }

    /// The lots of a cell in the deposit's order.
    fn live(&self, cell: u32, fine_only: bool) -> Vec<Taken<'_>> {
        self.lots[&cell]
            .iter()
            .map(|(key, lot)| {
                let order = &self.orders[&(cell, key.clone())];
                let day = order.t_blow.div_euclid(DAY);
                let fine = self.ticks.get(&(key.2.clone(), day)).is_some_and(|s| s / lot.p_in < 1e-4);
                Taken { key, lot, order, day, fine }
            })
            .filter(|x| x.fine || !fine_only)
            .collect()
    }

    fn taken(&self, cell: u32, fine_only: bool) -> Vec<Taken<'_>> {
        let (mut held, mut phase, mut out) = (Vec::<(i64, f64)>::new(), None, Vec::new());
        for x in self.live(cell, fine_only) {
            if phase != Some(x.key.0) {
                held.clear();
                phase = Some(x.key.0);
            }
            held.retain(|h| h.0 > x.key.1);
            if held.iter().map(|h| h.1).sum::<f64>() + x.lot.size <= 500.0 + 1e-9 {
                held.push((x.lot.t_out, x.lot.size));
                out.push(x);
            }
        }
        out
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [flight, look, seen] = &a[..] else { panic!("usage: counts <flight dir> <new look dir> <seen look dir>") };
    let new = Run::new(&format!("{flight}/sn"), &format!("{flight}/walk.tsv"), look);
    for (life, d, cell) in CELLS {
        for (set, fine) in [("fine", true), ("every", false)] {
            let all = new.live(cell, fine);
            let taken = new.taken(cell, fine);
            let charged = |v: &[Taken]| v.iter().filter(|x| x.lot.unknown).count() as f64 / 4.0;
            println!("charge\t{life}\t{d}\t{set}\t{}\t{}\t{}\t{}", all.len() as f64 / 4.0, charged(&all), taken.len() as f64 / 4.0, charged(&taken));
        }
    }
    let old = Run::new(&format!("{seen}/sn"), &format!("{seen}/walk-news.tsv"), seen);
    for (period, run, dump) in [("Feb-Jul", &new, format!("{flight}/base-3404-lots.tsv")), ("seen", &old, format!("{flight}/seen-lots.tsv"))] {
        let text = read(&dump);
        let usd: HashMap<(u32, String, String, i64), f64> = table(&text)
            .filter(|r| r["cell"] == "3404")
            .map(|r| ((int(&r, "phase") as u32, r["coin"].to_string(), r["sd"].to_string(), int(&r, "t_in")), num(&r, "usd")))
            .collect();
        let t = run.taken(3404, true);
        let late: Vec<i64> = t.iter().map(|x| x.key.1 - x.order.t_order).collect();
        let money: Vec<f64> = t.iter().map(|x| usd[&(x.key.0, x.key.2.clone(), x.key.4.clone(), x.key.1)]).collect();
        let total: f64 = money.iter().sum();
        let lots = t.len() as f64;
        println!("late\t{period}\tlots_a_grid\t{}\tusd\t{:.1}\tmin_ms\t{}", lots / 4.0, total / 4.0, late.iter().min().expect("a lot"));
        for (label, to) in [("1 ms", 1), ("2 ms", 2), ("4 ms", 4), ("under 10 ms", 9)] {
            let k: Vec<usize> = (0..t.len()).filter(|&i| late[i] <= to).collect();
            println!("late\t{period}\t{label}\t{:.1}\t{:.1}", 100.0 * k.len() as f64 / lots, 100.0 * k.iter().map(|&i| money[i]).sum::<f64>() / total);
        }
        let mut coins: HashMap<&str, usize> = HashMap::new();
        for x in &t {
            *coins.entry(x.key.2.as_str()).or_default() += 1;
        }
        let mut busiest: Vec<usize> = coins.values().copied().collect();
        busiest.sort_unstable_by(|a, b| b.cmp(a));
        let distinct: HashSet<&str> = coins.keys().copied().collect();
        let col = |name: &str, v: String| println!("column\t{period}\t{name}\t{v}");
        let med = |f: &dyn Fn(&Taken) -> f64| median(t.iter().map(f).collect());
        col("stick: blow_pct, % (median)", format!("{:.3}", med(&|x| x.order.blow_pct)));
        col("stick: its fastest 1 s, max1s_pct (median)", format!("{:.3}", med(&|x| x.order.max1s_pct)));
        col("ms from the 5 % print to the order's arrival (median)", format!("{}", med(&|x| (x.order.t_order - x.order.t_blow) as f64)));
        let vol: Vec<f64> = t.iter().filter_map(|x| run.vol.get(&(x.key.2.clone(), x.day - 1)).copied()).collect();
        col("the coin's $ of the day before, M$ (median)", format!("{:.1}", median(vol) / 1e6));
        col("coins / share of lots of the five busiest, %", format!("{} / {:.0}", distinct.len(), 100.0 * busiest.iter().take(5).sum::<usize>() as f64 / lots));
        col("ms from the arrival to the fill (median)", format!("{}", median(late.iter().map(|&x| x as f64).collect())));
    }
}
