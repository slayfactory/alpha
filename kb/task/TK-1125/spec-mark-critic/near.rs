// TK-1125 critic, 25.12.2026: the mark rows beside given moments (stored rows of the mark only; no tape, no book, no engine).
// in: ev.tsv = id kind coin way t(ms); out: one line an event. Rows and resets as in looks/src/markevent/fade/rec.rs::steps.
use std::{collections::BTreeMap, fs, io::Write, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};
struct Ev { id: String, kind: String, way: f64, t: i64 }
fn marks(s: &str) -> Vec<(i64, f64, f64)> {
    let mut v: Vec<(i64, f64, f64)> = vec![];
    for d in ["/dev/shm/tk1125-mark", "/dev/shm/tk1125-mev-mark"] {
        for r in fs::read(format!("{d}/{s}.mk")).unwrap_or_default().chunks_exact(24) {
            let g = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap());
            v.push((g(0), g(8) as f64, g(16) as f64));
        }
    }
    v.sort_by_key(|x| x.0); v.dedup_by_key(|x| x.0); v
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut by: BTreeMap<String, Vec<Ev>> = BTreeMap::new();
    for l in fs::read_to_string(&a[1]).unwrap().lines() {
        let f: Vec<&str> = l.split('\t').collect();
        by.entry(f[2].into()).or_default().push(Ev { id: f[0].into(), kind: f[1].into(), way: f[3].parse().unwrap(), t: f[4].parse().unwrap() });
    }
    let coins: Vec<(String, Vec<Ev>)> = by.into_iter().collect();
    let next = AtomicUsize::new(0); let out: Mutex<Vec<String>> = Mutex::new(vec![]);
    std::thread::scope(|sc| for _ in 0..2 { sc.spawn(|| loop {
        let i = next.fetch_add(1, Ordering::Relaxed); if i >= coins.len() { break }
        let (sym, evs) = &coins[i]; let v = marks(sym); let n = v.len();
        // move of the row in %, reset = apart by more than 1.5 s, or mark 15 % off the index and not at the cap
        let mv: Vec<(f64, bool)> = (0..n).map(|j| { if j == 0 { return (f64::NAN, true) } let (p, x) = (v[j - 1], v[j]); let m = (x.1 / p.1 - 1.0) * 100.0; let cap = (m.abs() - 3.0).abs() < 0.005; (m, x.0 - p.0 > 1500 || ((x.1 / x.2 - 1.0).abs() > 0.15 && !cap)) }).collect();
        let mut loc = String::new();
        for e in evs {
            let k = v.partition_point(|r| r.0 <= e.t); // rows at or before the moment
            let has = k > 0 && e.t - v[k - 1].0 <= 1500;
            let z = |j: usize| if j < n && !mv[j].1 { e.way * mv[j].0 } else { f64::NAN };
            let (dt0, m0, m_1) = if has { ((e.t - v[k - 1].0) as f64, z(k - 1), if k > 1 { z(k - 2) } else { f64::NAN }) } else { (f64::NAN, f64::NAN, f64::NAN) };
            let (dt1, m1) = if k < n && v[k].0 - e.t <= 1500 { ((v[k].0 - e.t) as f64, z(k)) } else { (f64::NAN, f64::NAN) };
            let since = |lim: f64| { let mut j = k; let mut r = f64::NAN; while has && j > 0 && e.t - v[j - 1].0 <= 60_000 { j -= 1; if z(j) >= lim { r = (e.t - v[j].0) as f64; break } } r };
            let to = |lim: f64| { let mut j = k; let mut r = f64::NAN; while has && j < n && v[j].0 - e.t <= 60_000 { if z(j) >= lim { r = (v[j].0 - e.t) as f64; break } j += 1 } r };
            let back = |sec: i64| { let q = v.partition_point(|r| r.0 <= e.t - sec * 1000); if has && q > 0 && e.t - sec * 1000 - v[q - 1].0 <= 1500 { e.way * (v[k - 1].1 / v[q - 1].1 - 1.0) * 100.0 } else { f64::NAN } };
            let mpx = if has { v[k - 1].1 / 1e8 } else { f64::NAN }; let off = if has { e.way * (v[k - 1].1 / v[k - 1].2 - 1.0) * 100.0 } else { f64::NAN };
            loc += &format!("{}\t{}\t{}\t{:.4}\t{:.4}\t{}\t{:.4}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.10}\n", e.id, e.kind, dt0, m0, m_1, dt1, m1, since(1.0), since(0.3), to(1.0), to(0.3), back(5), back(60), off, mpx);
        }
        out.lock().unwrap().push(loc);
    }); });
    let mut f = fs::File::create(&a[2]).unwrap();
    writeln!(f, "id\tkind\tdt0\tm0\tm_1\tdt1\tm1\tsince1\tsince03\tto1\tto03\tback5\tback60\toff\tmark").unwrap();
    for s in out.into_inner().unwrap() { f.write_all(s.as_bytes()).unwrap(); }
}
