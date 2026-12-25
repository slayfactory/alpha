// TK-1125 H-581, the verifier's own reader. No crate of the project. rustc -O eav.rs -C link-arg=-l:libzstd.so.1
use std::collections::{BTreeMap, HashMap};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
extern "C" { fn ZSTD_decompress(d: *mut u8, dc: usize, s: *const u8, sc: usize) -> usize; }
const MK: f64 = 1.4e-4; const TK: f64 = 3.5e-4; const DAY: i64 = 86_400_000;
const D0: i64 = 20_727; const D1: i64 = 20_805;

#[derive(Clone, Copy)] struct P { t: i64, p: f64, q: f64, bm: bool }
fn unz(s: &[u8], n: usize) -> Vec<u8> { let mut o = vec![0u8; n]; let r = unsafe { ZSTD_decompress(o.as_mut_ptr(), n, s.as_ptr(), s.len()) }; assert_eq!(r, n, "zstd"); o }
fn vi(b: &[u8], i: &mut usize) -> u64 { let (mut r, mut s) = (0u64, 0); loop { let c = b[*i]; *i += 1; r |= u64::from(c & 0x7f) << s; if c < 0x80 { return r } s += 7; } }
fn date(d: i64) -> String { let z = d + 719_468; let e = z.div_euclid(146_097); let o = z.rem_euclid(146_097); let y = (o - o / 1460 + o / 36_524 - o / 146_096) / 365; let doy = o - (365 * y + y / 4 - y / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; format!("{:04}-{m:02}-{dd:02}", y + e * 400 + i64::from(m <= 2)) }
fn tape(coin: &str, d: i64) -> Vec<P> {
    assert!(d <= D1 && d >= D0 - 1, "closed day {d}");
    let Ok(b) = std::fs::read(format!("/data/p42-tk599/tick-store/{coin}/{coin}-{}.tk", date(d))) else { return vec![] };
    let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
    let step = u64::from_le_bytes(b[80..88].try_into().unwrap());
    let (n, ra, ca, qd, rq) = (u(28), u(64), u(68), u(76), u(88));
    let a = unz(&b[96..96 + ca], ra); let q = unz(&b[96 + ca..], rq);
    let mut px = i64::from_le_bytes(a[0..8].try_into().unwrap()); let g = i64::from_le_bytes(a[8..16].try_into().unwrap());
    let (mut i, mut j, mut off) = (16, 0, 0u64); let ten = 10f64.powi(qd as i32); let mut o = Vec::with_capacity(n);
    for _ in 0..n { let z = vi(&a, &mut i); px += ((z >> 1) as i64 ^ -((z & 1) as i64)) * g; let w = vi(&a, &mut i); off += w >> 1; let k = vi(&q, &mut j) * step; o.push(P { t: d * DAY + off as i64, p: px as f64 / 1e8, q: k as f64 / ten, bm: w & 1 == 1 }); }
    o
}
struct T { h: HashMap<String, usize>, r: Vec<Vec<String>> }
impl T { fn rd(f: &str) -> T { let s = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f} {e}")); let mut l = s.lines(); let h = l.next().unwrap().split('\t').enumerate().map(|(i, x)| (x.to_string(), i)).collect(); T { h, r: l.map(|x| x.split('\t').map(String::from).collect()).collect() } }
  fn g<'a>(&self, r: &'a [String], c: &str) -> &'a str { &r[self.h[c]] } fn f(&self, r: &[String], c: &str) -> f64 { self.g(r, c).parse().unwrap_or(f64::NAN) } fn i(&self, r: &[String], c: &str) -> i64 { self.f(r, c) as i64 } }

#[derive(Clone)] struct O { grid: i64, coin: String, sd: f64, send: i64, gone: i64, px: f64, step: f64, m1: f64, fine: bool, filled: bool, usd: f64, stop: f64, net: f64, out: i64, how: i64 }
#[derive(Clone, Copy, PartialEq)] enum K { Live, Aft(i64), Pre(f64) } // Pre(9.0) = with the entry
#[derive(Clone, Copy)] struct R { k: K, take: f64, share: f64 } // take 0 = half of the 1-s move
#[derive(Clone, Copy)] struct V { f: i64, strict: bool, stopms: bool, rej: u8, refill: u8, die: bool, market: bool, moved: bool }
// stopms: a lot that ends by its stop: nothing from the whole ms on in which the stop's price prints (first such print from the news of the fill on)
// rej: 0 = last print through (any side), 1 = never, 2 = last print of the other side through (a taker buy at or under a bought price)
// refill: 0 = the stored result, 1 = none (lot gone), strict: the ms of arrival does not pay; stopms: the take is dead from the ms the stop's price prints
#[derive(Clone, Copy, Default)] struct X { pnl: f64, pos: bool, naked: f64, npnl: f64, nst: bool, stood: bool, sent: bool, fate: u8 } // fate 0 kept, 1 refilled, 2 rejected, 3 rests unfilled

fn thr(o: &O, p: &P) -> bool { o.sd * (p.p - o.px) < 0.0 }
fn worst(o: &O, x: &[P], t: i64, sell: bool) -> Option<(usize, f64)> { // close by market: first print of that taker side, worst of its ms
    let want = sell == (o.sd > 0.0); let s = x.partition_point(|p| p.t < t); let i = (s..x.len()).find(|&i| x[i].bm == want)?;
    let mut w = x[i].p; let dir = if sell { -o.sd } else { o.sd }; for p in &x[i..] { if p.t != x[i].t { break } if p.bm == want && dir * (p.p - w) > 0.0 { w = p.p } } Some((i, w)) }

fn sim(o0: &O, x: &[P], r: &R, v: &V, base: i64) -> X {
    let mut o = o0.clone(); let mut z = X::default(); let f = v.f;
    let mut fi = if o.filled { let s = x.partition_point(|p| p.t < o.gone); (s..x.len()).take_while(|&i| x[i].t == o.gone).find(|&i| x[i].bm == (o.sd > 0.0) && thr(&o, &x[i])).expect("fill print") } else { x.len() };
    let there = o.send + f; let late = if v.moved { o.gone <= there } else { o.gone < there };
    if o.filled && f > base && late {
        let s = x.partition_point(|p| if v.moved { p.t <= there } else { p.t < there });
        let sb = x.partition_point(|p| p.t < there);
        let rj = match v.rej { 0 => sb > 0 && thr(&o, &x[sb - 1]), 1 => false, _ => x[..sb].iter().rev().find(|p| p.bm != (o.sd > 0.0)).is_some_and(|p| o.sd * (p.p - o.px) <= 0.0) };
        let nx = if rj { None } else { (s.max(fi)..x.len()).take_while(|&i| x[i].t < o.out).find(|&i| x[i].bm == (o.sd > 0.0) && thr(&o, &x[i])) };
        match nx { Some(i) if v.refill == 0 => { fi = i; o.gone = x[i].t; z.fate = 1 } _ => { z.fate = if rj { 2 } else { 3 }; o.filled = false; fi = x.len(); o.gone = if rj || v.die { there + base } else { o.out } } }
    }
    let live = o.net * o.usd;
    if r.k == K::Live { if o.filled { z.pnl = live; z.pos = true } return z }
    let k = if r.take > 0.0 { r.take / 100.0 } else { o.m1 / 200.0 };
    let n = o.px * (1.0 + o.sd * k) / o.step; let lim = o.step * if o.sd > 0.0 { (n - 1e-6).ceil() } else { (n + 1e-6).floor() };
    let bey = |p: &P| p.bm == (o.sd < 0.0) && o.sd * (p.p - lim) >= o.step * (1.0 - 1e-6);
    let cancel = o.gone + f - base;
    let stand = match r.k { K::Aft(d) => { if !o.filled { return z } o.gone + if f > base { d.max(f) } else { d } } K::Pre(a) if a > 1.0 => o.send + f,
        K::Pre(a) => { let s = x.partition_point(|p| p.t < o.send); match (s..x.len()).take_while(|&i| if o.filled { i <= fi } else { x[i].t < cancel }).find(|&i| o.sd * (x[i].p / o.px - 1.0) <= a + 1e-12) { Some(i) => x[i].t + f, None => { if o.filled { z.pnl = live; z.pos = true } return z } } } K::Live => unreachable!() };
    z.sent = true; z.stood = o.filled && stand < o.gone;
    let on = |t: i64| if v.strict { t > stand } else { t >= stand };
    let mut left = o.usd * r.share / o.px; let mut sold = 0.0; let mut t1 = None; let mut cov = None;
    if matches!(r.k, K::Pre(_)) {
        let sp = lim * (1.0 + o.sd * o.stop);
        for i in x.partition_point(|p| p.t < stand)..x.len() { let p = &x[i];
            if (o.filled && i >= fi) || (!o.filled && p.t >= cancel) { break }
            if let Some(t) = t1 { if p.t >= t + f { if v.market { break } if o.sd * (p.p - sp) >= 0.0 { if let Some((j, w)) = worst(&o, x, p.t + f, false) { if !o.filled || j < fi { cov = Some(w); z.nst = true } } break } } }
            if on(p.t) && bey(p) && left > 0.0 { let c = p.q.min(left); left -= c; sold += c; t1.get_or_insert(p.t); } }
        if let Some(t) = t1 {
            if v.market { cov = Some(worst(&o, x, t + f, false).map_or(x[x.len() - 1].p, |a| a.1)) } else if cov.is_none() && !o.filled { cov = Some(worst(&o, x, cancel, false).map_or(x[x.len() - 1].p, |a| a.1)) }
            let (c, fee) = cov.map_or((o.px, MK), |c| (c, TK)); z.naked = sold * o.px; z.npnl = sold * (o.sd * (lim - c) - lim * MK - c * fee); z.pnl = z.npnl; z.pos = true }
    }
    if !o.filled || z.nst { return z }
    z.pos = true; let mut long = o.usd; if sold > 0.0 { if v.market { left = 0.0 } else { long = (o.usd - sold * o.px).max(0.0) } } left = left.min(long / o.px);
    let sp = o.px * (1.0 - o.sd * o.stop); let mut got = 0.0;
    let ts = if v.stopms && o.how == 4 { x[fi + 1..].iter().find(|p| p.t >= o.gone + base && o.sd * (p.p - sp) <= 0.0).map_or(o.out - f, |p| p.t) } else { i64::MAX };
    for p in &x[fi + 1..] { if p.t > o.out - f || p.t >= ts || left <= 0.0 { break }
        if on(p.t) && bey(p) { let c = p.q.min(left); left -= c; got += c } }
    z.pnl += got * (o.sd * (lim - o.px) - (lim + o.px) * MK) + (long - got * o.px).max(0.0) * o.net; z
}

#[derive(Default, Clone)] struct S { usd: f64, minus: f64, fall: f64, n: f64, won: f64, npnl: f64, nk_f: f64, nk_n: f64, nst: f64, stood: f64, mon: [f64; 3], sh: f64, eve: f64, lng: f64 }
fn sums(os: &[O], z: &[X], gr: &[i64], fine: bool) -> S { let mut s = S::default(); let g = gr.len() as f64; let mut day = vec![0.0; (D1 - D0 + 1) as usize];
    let mut ix: Vec<usize> = (0..os.len()).filter(|&i| os[i].fine == fine).collect(); ix.sort_by_key(|&i| os[i].gone);
    for &gg in gr { let (mut e, mut pk, mut fl) = (0.0f64, 0.0f64, 0.0f64);
        for &i in &ix { let (o, z) = (&os[i], &z[i]); if o.grid != gg { continue } if o.filled && z.stood { s.stood += 1.0 / g } if z.naked > 0.0 { if o.filled { s.nk_f += 1.0 / g } else { s.nk_n += 1.0 / g } } if z.nst { s.nst += 1.0 / g } s.npnl += z.npnl / g;
            if !z.pos { continue } e += z.pnl; pk = pk.max(e); fl = fl.max(pk - e); s.usd += z.pnl / g; s.n += 1.0 / g; if z.pnl > 0.0 { s.won += 1.0 / g } else { s.minus += z.pnl / g }
            let d = o.gone.div_euclid(DAY); day[(d - D0) as usize] += z.pnl / g; s.mon[if d < 20_758 { 0 } else if d < 20_788 { 1 } else { 2 }] += z.pnl / g; if o.sd > 0.0 { s.lng += z.pnl / g }
            if !(o.gone >= 20_749 * DAY + 71_700_000 && o.gone <= 20_750 * DAY + 5_400_000) { s.eve += z.pnl / g } }
        s.fall += fl / g }
    let m = day.iter().sum::<f64>() / day.len() as f64; let sd = (day.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (day.len() - 1) as f64).sqrt(); s.sh = m / sd * 365f64.sqrt(); s }
fn band(os: &[O], a: &[X], b: &[X], g: f64) -> (f64, f64, f64) { let mut m: BTreeMap<(&str, i64), f64> = BTreeMap::new(); for i in 0..os.len() { if os[i].fine { *m.entry((&os[i].coin, os[i].gone.div_euclid(DAY))).or_default() += (a[i].pnl - b[i].pnl) / g } }
    let v: Vec<f64> = m.into_values().collect(); let mut st = 12345u64; let mut d: Vec<f64> = (0..4000).map(|_| (0..v.len()).map(|_| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); v[((st >> 33) as usize) % v.len()] }).sum()).collect(); d.sort_by(f64::total_cmp); (v.iter().sum(), d[100], d[3900]) }

fn main() {
    let mut steps: HashMap<(String, i64), f64> = HashMap::new();
    for m in ["10", "11", "12"] { for l in std::fs::read_to_string(format!("/data/tk1125/blow-elsewhere/ctx/2026-{m}/ticks.tsv")).unwrap().lines() { let f: Vec<&str> = l.split('\t').collect(); steps.insert((f[0].into(), f[1].parse().unwrap()), f[2].parse().unwrap()); } }
    let which = std::env::args().nth(1).unwrap(); // a = the stored 4 ms cell, four grids; b = the engine's own 8 ms cell; c = its 4 ms twin by the same reading (grid 0)
    let mut os: Vec<O> = vec![]; let mut refused = 0; let mut nolot = 0;
    let grids: Vec<i64> = if which == "a" { vec![0, 250, 500, 750] } else { vec![0] };
    let base = if which == "b" { 8 } else { 4 };
    // lots: key (grid, coin, sd, t_in) -> usd, net, t_out, stop
    let mut lots: HashMap<(i64, String, i64, i64), (f64, f64, i64, f64, i64)> = HashMap::new();
    if which == "a" { let t = T::rd("/data/tk1125/one-clock/out/f1/lots.tsv"); for r in &t.r { lots.insert((t.i(r, "phase"), t.g(r, "coin").into(), t.i(r, "sd").signum(), t.i(r, "t_in_ms")), (t.f(r, "size_usd"), t.f(r, "net_real"), t.i(r, "t_out_ms"), (t.f(r, "stop_px") / t.f(r, "p_in") - 1.0).abs(), t.i(r, "how"))); } }
    else { let t = T::rd(&format!("walk-{base}.tsv")); for r in t.r.iter().filter(|r| t.g(r, "cell") == "1504") { let sdx = t.f(r, "sd").signum(); let own = t.f(r, "own_px"); let own = if own.is_nan() { t.f(r, "real_px") } else { own }; let own = if own.is_nan() { nolot += 1; t.f(r, "tape_px") * (1.0 - sdx * 0.009) } else { own }; let b = (sdx * (own / t.f(r, "p_in") - 1.0) - MK - TK) * 1e4; lots.insert((0, t.g(r, "coin").into(), t.i(r, "sd").signum(), t.i(r, "t_in_ms")), (t.f(r, "notional_usd"), b * 1e-4, t.i(r, "t_out_ms"), f64::NAN, t.i(r, "how"))); } }
    let nl = lots.len(); let mut used = 0;
    for &g in &grids {
        let t = T::rd(&match which.as_str() { "a" => format!("/data/tk1125/exit-ahead/in/x1/p{g}/blow-orders.tsv"), "b" => "b8-0.tsv".into(), _ => "/data/tk1125/exit-ahead/in/x1/p0/blow-orders.tsv".to_string() });
        let model: HashMap<(String, i64, i64), (i64, f64)> = if which == "a" { let m = T::rd(&format!("/data/tk1125/exit-ahead/in/x1/p{g}/fills.tsv")); m.r.iter().map(|r| ((m.g(r, "coin").to_string(), m.i(r, "sd").signum(), m.i(r, "t_in_ms")), (m.i(r, "t_out_ms"), m.f(r, "net_bps") * 1e-4))).collect() } else { HashMap::new() };
        for r in &t.r { if t.g(r, "gone") == "not sent" { continue }
            let coin = t.g(r, "coin").to_string(); let d = t.i(r, "t_blow_ms").div_euclid(DAY); let step = *steps.get(&(coin.clone(), d - 1)).or_else(|| steps.get(&(coin.clone(), d))).unwrap(); let px = t.f(r, "price"); let sd = t.i(r, "sd").signum();
            let st = (t.f(r, "blow_pct") / 4.0).min(5.0) / 100.0; let filled = t.g(r, "gone") == "filled"; let gone = t.i(r, "t_gone_ms"); let fine = step / px < 1e-4;
            let mut o = O { grid: g, coin: coin.clone(), sd: sd as f64, send: t.i(r, "t_bounce_ms"), gone, px, step, m1: t.f(r, "max1s_pct"), fine, filled, usd: (5.0 / (st + MK + TK)).min(500.0), stop: st, net: 0.0, out: gone, how: 0 };
            if filled { match lots.get(&(g, coin.clone(), sd, gone)) { Some(l) => { used += 1; o.usd = l.0; o.net = l.1; o.out = l.2; o.how = l.4; if !l.3.is_nan() { o.stop = l.3 } } None if fine => { refused += 1; continue } None => if let Some(m) = model.get(&(coin, sd, gone)) { o.out = m.0; o.net = m.1 } else { continue } } }
            os.push(o) } }
    if which != "a" { // the 500 $ deposit, fine lots in the order of their fills
        let mut ix: Vec<usize> = (0..os.len()).filter(|&i| os[i].filled && os[i].fine).collect(); ix.sort_by_key(|&i| os[i].gone); let mut op: Vec<(i64, f64)> = vec![]; let mut kill = vec![];
        for i in ix { let g = os[i].gone; op.retain(|a| a.0 > g); if op.iter().map(|a| a.1).sum::<f64>() + os[i].usd > 500.0 { kill.push(i) } else { op.push((os[i].out, os[i].usd)) } } refused = kill.len(); kill.sort(); for i in kill.into_iter().rev() { os.remove(i); } }
    let gf = grids.len() as f64;
    println!("orders {} lots {nl} matched {used} refused {refused} no-book {nolot}; fine filled {} fine never {} coarse filled {} coarse never {}", os.len(), os.iter().filter(|o| o.fine && o.filled).count(), os.iter().filter(|o| o.fine && !o.filled).count(), os.iter().filter(|o| !o.fine && o.filled).count(), os.iter().filter(|o| !o.fine && !o.filled).count());
    // rows
    let mut rows: Vec<(String, R)> = vec![("live".into(), R { k: K::Live, take: 0.0, share: 1.0 })]; let tn = |k: f64| if k > 0.0 { format!("{k}%") } else { "half1s".into() };
    for d in [2, 4, 8] { for k in [2.0, 2.5, 3.0, 0.0] { rows.push((format!("aft{d} {}", tn(k)), R { k: K::Aft(d), take: k, share: 1.0 })) } }
    for a in [0.003, 0.005, 0.01, 9.0] { for k in [2.0, 2.5, 3.0, 0.0] { rows.push((format!("pre{} {}", if a > 1.0 { "send".into() } else { format!("{:.1}", a * 100.0) }, tn(k)), R { k: K::Pre(a), take: k, share: 1.0 })) } }
    rows.push(("pre1.0 half1s halflot".into(), R { k: K::Pre(0.01), take: 0.0, share: 0.5 }));
    let b0 = V { f: base, strict: false, stopms: false, rej: 0, refill: 0, die: false, market: false, moved: false };
    let mut vs: Vec<(&str, V)> = vec![("base", b0), ("arrival ms does not pay", V { strict: true, ..b0 }), ("stop's ms does not pay", V { stopms: true, ..b0 }), ("both", V { strict: true, stopms: true, ..b0 }), ("naked by market", V { market: true, ..b0 })];
    if which == "a" { for f in [8, 20] { let e = V { f, ..b0 }; let n = |s: &'static str, t: &'static str| if f == 8 { s } else { t };
        vs.push((n("8 report", "20 report"), e)); vs.push((n("8 engine: arrival ms dead", "20 engine: arrival ms dead"), V { moved: true, strict: true, ..e })); vs.push((n("8 no reject", "20 no reject"), V { rej: 1, ..e })); vs.push((n("8 reject by the ask", "20 reject by the ask"), V { rej: 2, ..e })); vs.push((n("8 late lots gone", "20 late lots gone"), V { refill: 1, ..e })); vs.push((n("8 unfilled die at arrival", "20 unfilled die at arrival"), V { die: true, ..e })); } }
    // walk
    let mut by: BTreeMap<String, Vec<usize>> = BTreeMap::new(); for (i, o) in os.iter().enumerate() { if o.fine || which == "a" { by.entry(o.coin.clone()).or_default().push(i) } }
    let cs: Vec<Vec<usize>> = by.into_values().collect(); let nx = AtomicUsize::new(0); let res: Mutex<Vec<(usize, Vec<X>, f64)>> = Mutex::new(vec![]); let nr = rows.len();
    std::thread::scope(|s| { for _ in 0..4 { s.spawn(|| loop { let j = nx.fetch_add(1, Relaxed); if j >= cs.len() { break } let mut l = cs[j].clone(); l.sort_by_key(|&i| os[i].send); let mut days: BTreeMap<i64, Vec<P>> = BTreeMap::new(); let mut loc = vec![];
        for i in l { let o = &os[i]; let (a, b) = (o.send - 1000, o.out.max(o.gone) + 20_000); let (da, db) = (a.div_euclid(DAY), b.div_euclid(DAY).min(D1)); days.retain(|d, _| *d >= da); let mut x = vec![]; for d in da..=db { let t = days.entry(d).or_insert_with(|| tape(&o.coin, d)); let (u, v) = (t.partition_point(|p| p.t < a), t.partition_point(|p| p.t < b)); x.extend_from_slice(&t[u..v]) }
            let mut out = Vec::with_capacity(nr * vs.len()); for (_, v) in &vs { for (_, r) in &rows { out.push(sim(o, &x, r, v, base)) } }
            let mut fl = 0.0; if o.filled { for p in x.iter().filter(|p| p.t >= o.gone && p.t < o.gone + 4 && p.bm == (o.sd < 0.0) && o.sd * (p.p / o.px - 1.0) >= 0.02) { fl += p.p * p.q } } loc.push((i, out, fl)) }
        res.lock().unwrap().extend(loc); }); } });
    let mut res = res.into_inner().unwrap(); res.sort_by_key(|r| r.0); let keep: Vec<O> = res.iter().map(|r| os[r.0].clone()).collect(); let col = |v: usize, r: usize| -> Vec<X> { res.iter().map(|a| a.1[v * nr + r]).collect() };
    let pr = |n: &str, s: &S| println!("{n:24} {:7.0} minus {:6.0} fall {:4.0} n {:4.0} won {:3.0}% sh {:5.1} mon {:.0}/{:.0}/{:.0} long {:.0} eve {:.0} | stood {:.0} nk filled {:.1} never {:.1} naked$ {:+.0} stopped {:.1}", s.usd, s.minus, s.fall, s.n, s.won / s.n * 100.0, s.sh, s.mon[0], s.mon[1], s.mon[2], s.lng, s.eve, s.stood, s.nk_f, s.nk_n, s.npnl, s.nst);
    for (vi, (vn, _)) in vs.iter().enumerate() {
        let lv = col(vi, 0); let ls = sums(&keep, &lv, &grids, true); let mut above = 0; let mut best = (f64::MIN, 0);
        println!("\n## {vn}: live {:.0} / {:.0} / {:.0}", ls.usd, ls.minus, ls.fall); if vi >= 5 { let c = |k: u8| res.iter().enumerate().filter(|(i, a)| keep[*i].fine && keep[*i].filled && a.1[vi * nr].fate == k).map(|(i, _)| i).collect::<Vec<_>>(); for k in 0..4 { let l = c(k); println!("  fate {k} (0 kept 1 refilled 2 rejected 3 rests unfilled): {} lots, stored $ a grid {:.0}", l.len(), l.iter().map(|&i| keep[i].net * keep[i].usd).sum::<f64>() / gf) } }
        for r in 1..nr { let c = col(vi, r); let s = sums(&keep, &c, &grids, true); if s.usd > ls.usd && !(which == "b" && (rows[r].0.starts_with("aft2") || rows[r].0.starts_with("aft4"))) { above += 1 } if s.usd > best.0 && !(which == "b" && (rows[r].0.starts_with("aft2") || rows[r].0.starts_with("aft4"))) { best = (s.usd, r) }
            if vi == 0 || ["aft2 2.5%", "aft4 2.5%", "aft4 half1s", "aft8 2.5%", "aft8 3%", "pre1.0 half1s", "pre0.3 half1s", "pre0.5 half1s"].contains(&rows[r].0.as_str()) { pr(&rows[r].0, &s); { let (d, a, b) = band(&keep, &c, &lv, gf); println!("      to live {d:+.0} [{a:+.0} .. {b:+.0}]"); let mut q = [0.0f64; 9]; for i in 0..keep.len() { if !keep[i].fine { continue } let (l, p) = (&lv[i], &c[i]); let u = 1.0 / gf; if l.pos && l.pnl <= 0.0 { q[0] += l.pnl * u; q[1] += p.pnl * u; if p.pnl > 0.0 { q[2] += u } else { q[3] += p.pnl * u } } else if l.pos { q[4] += l.pnl * u; q[5] += p.pnl * u } else if p.pos { q[6] += u; q[7] += p.pnl * u; if p.pnl < 0.0 { q[8] += p.pnl * u } } }
                println!("      losers {:.0} -> {:.0} (to plus {:.0} lots, still minus {:.0}) | winners {:.0} -> {:.0} | no lot, sold: {:.0} orders {:.0}, minuses {:.0}", q[0], q[1], q[2], q[3], q[4], q[5], q[6], q[7], q[8]) } } }
        println!("  rows above live: {above} of {}; best {} {:.0}", nr - 1, rows[best.1].0, best.0);
    }
    if which == "a" { for r in [0, 2, 12 + 12] { println!("coarse {} {:.0}", rows[r].0, sums(&keep, &col(0, r), &grids, false).usd) }
        let mut fl: Vec<f64> = res.iter().filter(|r| os[r.0].fine && r.2 > 0.0).map(|r| r.2).collect(); fl.sort_by(f64::total_cmp); println!("flash lots {} of 1625, p10 {:.0} p25 {:.0} med {:.0}", fl.len(), fl[fl.len() / 10], fl[fl.len() / 4], fl[fl.len() / 2]);
        let near = |k: i64| keep.iter().filter(|o| o.fine && o.filled && o.gone - o.send < k).count(); println!("fills under 8 ms from the send {} ; under 9 {} ; under 20 {}", near(8), near(9), near(20)); }
    if which == "a" { let e = vs.iter().position(|v| v.0 == "8 engine: arrival ms dead").unwrap(); let mut s = String::from("coin\tsd\tprice\tsend\tgone4\tfate\tusd\tnet\n"); for (i, o) in keep.iter().enumerate() { if o.grid == 0 && o.fine && o.filled { s += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", o.coin, o.sd, o.px, o.send, o.gone, res[i].1[e * nr].fate, o.usd, o.net * o.usd) } } std::fs::write("lots8.tsv", s).unwrap();
        println!("\n## grid 0 alone"); for n in ["base", "8 report", "8 engine: arrival ms dead"] { let vi = vs.iter().position(|v| v.0 == n).unwrap(); for r in [0usize, 10, 11, 12, 16, 24] { let s = sums(&keep, &col(vi, r), &[0], true); println!("{n:28} {:16} {:.0} / {:.0} / {:.0} n {:.0}", rows[r].0, s.usd, s.minus, s.fall, s.n) } } }
    let d: Vec<i64> = vec![]; let _ = d; println!("stop lots {} of fine filled", keep.iter().filter(|o| o.fine && o.filled && o.how == 4).count());
}
