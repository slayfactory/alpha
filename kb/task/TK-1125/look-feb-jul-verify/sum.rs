// TK-1125 verifier: the lots of the look summed by my own code - charge, deposit, fall, months - and the lots without a walked exit named.
// sum <walk.tsv> <runs dir> <cell> <charge cell> [dump.tsv]      rustc --edition 2021 -O sum.rs
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
const O: &str = "/data/tk1125/newdays/2026-02-01_2026-07-31"; const DAY: i64 = 86_400_000; const F: i64 = 20_485;
struct T { h: HashMap<String, usize>, r: Vec<Vec<String>> }
impl T {
    fn rd(f: &str) -> T { let s = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f} {e}")); let mut l = s.lines(); let h = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x.to_string(), i)).collect(); T { h, r: l.map(|x| x.split('\t').map(String::from).collect()).collect() } }
    fn g<'a>(&self, r: &'a [String], c: &str) -> &'a str { &r[*self.h.get(c).unwrap_or_else(|| panic!("no column {c}"))] }
    fn f(&self, r: &[String], c: &str) -> f64 { self.g(r, c).parse().unwrap_or(f64::NAN) } fn i(&self, r: &[String], c: &str) -> i64 { self.f(r, c) as i64 }
}
#[derive(Clone)] struct L { g: i64, coin: String, sd: i64, blow: i64, tin: i64, tout: i64, pin: f64, size: f64, model: f64, walked: Option<f64>, usd: f64, worst: f64, band: usize, fine: bool, vol: f64, how: i64, brk: bool, px: f64, how_px: f64, first: i64 }
fn band(v: f64) -> usize { if v.is_nan() { 9 } else { [5e6, 20e6, 70e6, 850e6].iter().take_while(|&&h| v >= h).count() } }
fn wq(v: &[f64]) -> f64 { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); let n = v.len().div_ceil(4); if n == 0 { 0.0 } else { v[v.len() - n..].iter().sum::<f64>() / n as f64 } }
fn deposit(v: &[L]) -> Vec<L> { let mut v = v.to_vec(); v.sort_by(|a, b| (a.g, a.tin, &a.coin).cmp(&(b.g, b.tin, &b.coin))); let mut o: Vec<L> = vec![]; let mut held: Vec<(i64, f64)> = vec![]; let mut g = -1; for l in v { if l.g != g { held.clear(); g = l.g; } held.retain(|h| h.0 > l.tin); if held.iter().map(|h| h.1).sum::<f64>() + l.size <= 500.0 + 1e-9 { held.push((l.tout, l.size)); o.push(l); } } o }
fn set(name: &str, v: &[L], usd: impl Fn(&L) -> f64) {
    let t = deposit(v); let n = t.len() as f64 / 4.0; let sum: f64 = t.iter().map(&usd).sum::<f64>() / 4.0; let won = t.iter().filter(|l| usd(l) > 0.0).count() as f64 / t.len() as f64;
    let mut dd = vec![]; for g in [0, 250, 500, 750] { let mut e: Vec<(i64, f64)> = t.iter().filter(|l| l.g == g).map(|l| (l.tout, usd(l))).collect(); e.sort_by_key(|x| x.0); let (mut c, mut top, mut d) = (0f64, 0f64, 0f64); for x in e { c += x.1; top = top.max(c); d = d.max(top - c); } dd.push(d); }
    let mut m = [0f64; 6]; for l in &t { let d = (l.tout.min((F + 181) * DAY - 4 * 3_600_000 - 1) + 4 * 3_600_000).div_euclid(DAY) - F; let k = [28, 59, 89, 120, 150, 181].iter().position(|&e| d < e).unwrap(); m[k] += usd(l) / 4.0; }
    let w = t.iter().min_by(|a, b| usd(a).total_cmp(&usd(b))).unwrap();
    println!("{name}\t$ {sum:.1}\ttrades {n}\twon {:.1} %\tfall {:.1} (grids {})\tR {:.3}\tworst {:.1} {} {} {}\tmonths {}", won * 100.0, dd.iter().sum::<f64>() / 4.0, dd.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join("/"), sum / n / 5.0, usd(w), w.coin, w.sd, w.tin, m.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" / "));
}
fn main() {
    // MARK=ref: the fine mark by the last print before the blow, not by our own price; POOL=<coin>: that coin's lots out of the charge pool
    let (by_ref, no_pool) = (std::env::var("MARK").is_ok(), std::env::var("POOL").unwrap_or_default());
    let a: Vec<String> = std::env::args().collect(); let (cell, base) = (a[3].as_str(), a[4].as_str());
    let mut days: HashMap<(String, i64), f64> = HashMap::new(); let t = T::rd(&format!("{O}/list/days.tsv")); for r in &t.r { days.insert((t.g(r, "sym").into(), t.i(r, "day")), t.f(r, "usd")); }
    let mut first: HashMap<String, i64> = HashMap::new(); for r in &t.r { let e = first.entry(t.g(r, "sym").into()).or_insert(i64::MAX); *e = (*e).min(t.i(r, "day")); }
    let mut step: HashMap<(String, i64), f64> = HashMap::new(); for q in 2..=7 { for l in std::fs::read_to_string(format!("{O}/ctx-db/2026-0{q}/ticks.tsv")).unwrap().lines() { let v: Vec<&str> = l.split('\t').collect(); step.insert((v[0].into(), v[1].parse().unwrap()), v[2].parse().unwrap()); } }
    let mut brk: HashSet<(String, i64)> = HashSet::new(); let t = T::rd(&format!("{O}/broken.tsv")); for r in &t.r { brk.insert((t.g(r, "coin").into(), t.i(r, "ms"))); }
    let mut blow: HashMap<(String, i64, String, i64, i64), (i64, f64)> = HashMap::new();
    for g in [0, 250, 500, 750] { let t = T::rd(&format!("{}/p{g}/blow-orders.tsv", a[2])); for r in &t.r { if t.g(r, "gone") == "filled" { blow.insert((t.g(r, "cell").into(), g, t.g(r, "coin").into(), t.i(r, "sd"), t.i(r, "t_gone_ms")), (t.i(r, "t_blow_ms"), t.f(r, "ref_price"))); } } }
    let t = T::rd(&a[1]); let mut all: Vec<L> = vec![]; let mut gaps: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
    for r in &t.r { let c = t.g(r, "cell"); if (c != cell && c != base) || t.g(r, "coin") == "LYNUSDT" { continue }
        let (g, coin, sd, tin) = (t.i(r, "phase"), t.g(r, "coin").to_string(), t.i(r, "sd"), t.i(r, "t_in_ms")); let (b, refp) = blow[&(c.to_string(), g, coin.clone(), sd, tin)]; let d = b.div_euclid(DAY);
        let vol = days.get(&(coin.clone(), d - 1)).copied().unwrap_or(f64::NAN); let model = t.f(r, "net_bps"); let walked = (t.g(r, "status") == "walked").then(|| t.f(r, "real_net_bps"));
        if c == base && coin != no_pool { if let Some(w) = walked { gaps.entry(band(vol)).or_default().push(model - w); } } if c != cell { continue }
        let pin = t.f(r, "p_in"); let st = step.get(&(coin.clone(), d)).copied().unwrap_or(f64::NAN); let tout = t.i(r, "t_out_ms");
        let sh = |p: &str| { let (x, u) = (t.f(r, p), t.f(r, "real_px")); if walked.is_some() && x.is_finite() { sd as f64 * (x - u) / pin * 1e4 } else { 0.0 } };
        let (own, aft) = (sh("own_px"), sh("after_px"));
        all.push(L { g, sd, blow: b, tin, tout, pin, size: t.f(r, "notional_usd"), model, walked, usd: own, worst: aft, band: band(vol), fine: st / (if by_ref { refp } else { pin }) < 1e-4, vol, how: t.i(r, "how"), brk: brk.contains(&(coin.clone(), tout)) || brk.contains(&(coin.clone(), b - 1000)), px: t.f(r, "p_out"), how_px: t.f(r, "own_px"), first: d - first.get(&coin).copied().unwrap_or(0), coin });
    }
    let ch: BTreeMap<usize, f64> = gaps.iter().map(|(b, v)| (*b, wq(v))).collect(); println!("charge of cell {base}, bps by band of the day before's $ (0 under 5 M .. 4 over 850 M; 9 none): {}", ch.iter().map(|(b, x)| format!("{b}:{x:.1} of {}", gaps[b].len())).collect::<Vec<_>>().join("  "));
    let raw = |l: &L| if l.walked.is_none() { l.model * l.size * 1e-4 } else { l.usd };
    let any = wq(&gaps.values().flatten().copied().collect::<Vec<_>>());
    for l in &mut all { let last = l.walked.unwrap_or(l.model - ch.get(&l.band).copied().unwrap_or(any)); let (own, aft) = (last + l.usd, last + l.worst); l.usd = own * l.size * 1e-4; l.worst = own.min(aft).min(last) * l.size * 1e-4; }
    let fine: Vec<L> = all.iter().filter(|l| l.fine).cloned().collect(); let dep = deposit(&fine); println!("lots all {} fine {} (a grid {} / {})", all.len(), fine.len(), all.len() as f64 / 4.0, fine.len() as f64 / 4.0);
    for (n, v) in [("fine", &fine), ("every", &all)] { set(n, v, |l| l.usd); set(&format!("{n} worst of three"), v, |l| l.worst); set(&format!("{n} engine price"), v, |l| l.model * l.size * 1e-4);
        let f = |k: &dyn Fn(&L) -> bool| v.iter().filter(|l| k(l)).cloned().collect::<Vec<L>>();
        set(&format!("{n} without lots with no walked exit"), &f(&|l| l.walked.is_some()), |l| l.usd); set(&format!("{n} without a broken warm-up"), &f(&|l| !l.brk), |l| l.usd); set(&format!("{n} without either"), &f(&|l| !l.brk && l.walked.is_some()), |l| l.usd);
        set(&format!("{n} those lots at the worst price"), v, |l| if l.brk || l.walked.is_none() { l.worst } else { l.usd }); set(&format!("{n}, a lot without a walked exit at the raw print"), v, raw); set(&format!("{n} loss capped at 500"), v, |l| l.usd.max(-500.0));
        set(&format!("{n} without a coin's first 3 days"), &f(&|l| l.first > 2), |l| l.usd); }
    let un: Vec<&L> = dep.iter().filter(|l| l.walked.is_none()).collect(); println!("fine lots the deposit took without a walked exit: {} rows, {} a grid, $ a grid charged {:.1}, at the engine's price {:.1}", un.len(), un.len() as f64 / 4.0, un.iter().map(|l| l.usd).sum::<f64>() / 4.0, un.iter().map(|l| l.model * l.size * 1e-4).sum::<f64>() / 4.0);
    let mut by: BTreeMap<String, (usize, f64)> = BTreeMap::new(); for l in &dep { let e = by.entry(l.coin.clone()).or_default(); e.0 += 1; e.1 += l.usd / 4.0; } let mut c: Vec<_> = by.into_iter().collect(); c.sort_by(|x, y| y.1 .1.total_cmp(&x.1 .1)); println!("coins {}: best {} | worst {}", c.len(), c.iter().take(8).map(|x| format!("{} {:.0} ({})", x.0, x.1 .1, x.1 .0)).collect::<Vec<_>>().join(", "), c.iter().rev().take(5).map(|x| format!("{} {:.0} ({})", x.0, x.1 .1, x.1 .0)).collect::<Vec<_>>().join(", "));
    if let Some(p) = a.get(5) { let mut s = String::from("grid\tcoin\tsd\tblow\ttin\ttout\tpin\tsize\tmodel_bps\twalked\tusd\tworst\tband\tvol\thow\tbrk\tpx\town_px\tfirst\tdep\tfine\n"); let took: HashSet<(i64, String, i64)> = dep.iter().map(|l| (l.g, l.coin.clone(), l.tin)).collect(); for l in &all { let _ = writeln!(s, "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{:.4}\t{:.4}\t{}\t{:.0}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", l.g, l.coin, l.sd, l.blow, l.tin, l.tout, l.pin, l.size, l.model, l.walked.map_or("-".into(), |x| format!("{x:.3}")), l.usd, l.worst, l.band, l.vol, l.how, u8::from(l.brk), l.px, l.how_px, l.first, u8::from(took.contains(&(l.g, l.coin.clone(), l.tin)) && l.fine), u8::from(l.fine)); } std::fs::write(p, s).unwrap(); }
}
