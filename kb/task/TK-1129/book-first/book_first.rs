// TK-1129, H-667: does the book's best price (`bookTicker`) show a stick's moments before the trade print does? Reads the raw
// Tardis minutes of the stick windows (TK-1125 H-586 part B: `<COIN>-<unix minute>.gz`, lines `<arrival> <combined-stream JSON>`).
// usage: book_first <raw dir> <marks25.tsv> <out dir>     (rustc -O -C target-cpu=native book_first.rs; no crates, zlib by link)
//
// Moments of a stick (version 4, as `tipquotes::marks::moments` kind 2): the first print 5 % from `ref` ("five"), the first print
// 2 % back from the running extreme after that ("back"), and the print that made that extreme ("ext").
// A quote shows a moment in two strengths: "either" = bid or ask has the price (the side a market order eats), "both" = bid and
// ask have it. Lead = arrival of the first such print less arrival of the first such quote, ms (above 0 = the book first).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

#[link(name = "z")]
extern "C" {
    fn gzopen(path: *const u8, mode: *const u8) -> *mut u8;
    fn gzread(file: *mut u8, buf: *mut u8, len: u32) -> i32;
    fn gzclose(file: *mut u8) -> i32;
}

/// A quote this much before the print is not that print's: an unconfirmed show (brief item 3).
const CONFIRM_US: i64 = 50_000;
/// Prints of the coin in 10 ms above which the moment is a crowd's (`live-door.md`).
const CROWD: usize = 294;
/// A second whose middle news is above this is a late one, us.
const LATE_US: i64 = 8_000;
const WING_MS: i64 = 60_000;

#[derive(Clone, Copy)]
struct Print {
    t: i64,
    e: i64,
    rx: i64,
    p: i64,
    bytes: u32,
}

#[derive(Clone, Copy)]
struct Quote {
    t: i64,
    e: i64,
    rx: i64,
    bid: i64,
    ask: i64,
    bytes: u32,
}

#[derive(Clone)]
struct Stick {
    coin: String,
    d: i64,
    t0: i64,
    r: i64,
}

fn e8(s: &str) -> Option<i64> {
    if s.contains('e') {
        return s.parse::<f64>().ok().map(|x| (x * 1e8).round() as i64);
    }
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let mut v = int.parse::<i64>().ok()?.checked_mul(100_000_000)?;
    let mut scale = 10_000_000_i64;
    for c in frac.chars() {
        v += i64::from(c.to_digit(10)?) * scale;
        scale /= 10;
    }
    Some(v)
}

fn number(json: &str, key: &str) -> Option<i64> {
    let at = json.find(key)? + key.len();
    let rest = json.get(at..)?;
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest.get(..end)?.parse().ok()
}

fn text<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let at = json.find(key)? + key.len();
    json.get(at..)?.split_once('"').map(|x| x.0)
}

/// `2026-11-02T04:38:00.0970872Z` as us since 1970.
fn arrival(s: &str) -> Option<i64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    let frac = s.get(20..26)?.parse::<i64>().ok()?;
    Some((days * 86_400 + n(11, 13)? * 3_600 + n(14, 16)? * 60 + n(17, 19)?) * 1_000_000 + frac)
}

fn read_gz(path: &str) -> Option<Vec<u8>> {
    let c = format!("{path}\0");
    // SAFETY: the strings end in a nul; the buffer is as long as said.
    unsafe {
        let f = gzopen(c.as_ptr(), b"rb\0".as_ptr());
        if f.is_null() {
            return None;
        }
        let mut out = Vec::new();
        let mut buf = vec![0u8; 1 << 20];
        loop {
            let n = gzread(f, buf.as_mut_ptr(), buf.len() as u32);
            if n <= 0 {
                break;
            }
            out.extend_from_slice(&buf[..n as usize]);
        }
        gzclose(f);
        Some(out)
    }
}

/// The prints and quotes of a coin's minutes, in the order of arrival.
fn load(dir: &str, coin: &str, minutes: &BTreeSet<i64>) -> (Vec<Print>, Vec<Quote>, usize) {
    let (mut prints, mut quotes, mut missing) = (Vec::new(), Vec::new(), 0);
    for m in minutes {
        let Some(bytes) = read_gz(&format!("{dir}/{coin}-{m}.gz")) else {
            missing += 1;
            continue;
        };
        for line in bytes.split(|&b| b == b'\n') {
            let Ok(line) = std::str::from_utf8(line) else { continue };
            let Some((at, json)) = line.split_once(' ') else { continue };
            let Some(head) = json.get(..80.min(json.len())) else { continue };
            let trade = head.contains("@trade\"");
            if !trade && !head.contains("@bookTicker\"") {
                continue;
            }
            let (Some(rx), Some(t), Some(e)) = (arrival(at), number(json, "\"T\":"), number(json, "\"E\":")) else {
                continue;
            };
            if trade {
                // the insurance fund's and ADL records carry no price of the book
                if !json.contains("\"X\":\"MARKET\"") {
                    continue;
                }
                let Some(p) = text(json, "\"p\":\"").and_then(e8) else { continue };
                prints.push(Print { t, e, rx, p, bytes: json.len() as u32 });
            } else {
                let (Some(bid), Some(ask)) = (text(json, "\"b\":\"").and_then(e8), text(json, "\"a\":\"").and_then(e8)) else {
                    continue;
                };
                quotes.push(Quote { t, e, rx, bid, ask, bytes: json.len() as u32 });
            }
        }
    }
    prints.sort_by_key(|p| p.rx);
    quotes.sort_by_key(|q| q.rx);
    (prints, quotes, missing)
}

/// The side of a quote that has a price first (`either`) or last (`both`), for a move in direction `w`.
fn side(q: &Quote, w: i64, both: bool) -> i64 {
    if (w > 0) != both {
        q.ask
    } else {
        q.bid
    }
}

/// Has `price` reached `level` going in direction `w`?
fn at(price: i64, level: i64, w: i64) -> bool {
    w * (price - level) >= 0
}

#[derive(Clone)]
struct Row {
    coin: String,
    t: i64,
    kind: &'static str,
    long: bool,
    crowd: bool,
    late: bool,
    tens: usize,
    /// [either, both]: lead us, print T - quote T ms, print E - quote E ms; None = no quote showed it within 1 s after
    lead: [Option<(i64, i64, i64)>; 2],
}

/// One quote signal that went before the print's word.
#[derive(Clone, Copy)]
struct Fire {
    kind: &'static str,
    both: bool,
    confirmed: bool,
    first: bool,
    /// bps between the quote's price and the last print heard when it fired
    from_last: f64,
    /// bps between the quote's price and the confirming print's
    from_confirm: f64,
    crowd: bool,
}

#[derive(Default)]
struct Out {
    rows: Vec<Row>,
    fires: Vec<Fire>,
    sticks: usize,
    qualified: usize,
    bounced: usize,
    missing: usize,
    /// rx - E, us, of every print and quote of the windows
    news: [Vec<i64>; 2],
    /// of neighbours in arrival order whose E goes back by over 2 ms: [print after print, quote after quote, across]
    back: [[u64; 2]; 3],
    /// messages and bytes of [prints, quotes]; coin-seconds with any
    n: [u64; 2],
    bytes: [u64; 2],
    sec_bytes: [Vec<u64>; 2],
}

fn median(mut v: Vec<i64>) -> i64 {
    v.sort_unstable();
    v.get(v.len() / 2).copied().unwrap_or(0)
}

fn bps(a: i64, b: i64) -> f64 {
    ((a - b) as f64 / b as f64 * 1e4).abs()
}

/// Walks a stick as it was heard: a quote that shows the level before any print heard did is a signal.
/// `kind` "five": the level 5 % from `ref`. "back": 2 % back from the extreme of the prints heard.
fn signals(s: &Stick, prints: &[Print], quotes: &[Quote], both: bool, crowd_at: &dyn Fn(i64) -> usize, out: &mut Vec<Fire>) {
    let (d, end) = (s.d, s.t0 + WING_MS);
    let five = s.r + d * (s.r / 20);
    let (mut i, mut j) = (prints.partition_point(|p| p.t < s.t0), 0);
    j += quotes.partition_point(|q| q.t < s.t0);
    let (mut ext, mut ext_rx, mut last) = (None::<i64>, 0i64, s.r);
    let mut ext_t = s.t0;
    let (mut armed_five, mut armed_back) = (true, true);
    let (mut fired_five, mut fired_back) = (false, false);
    let mut five_heard = false;
    loop {
        let p = prints.get(i);
        let q = quotes.get(j);
        let print_next = match (p, q) {
            (Some(p), Some(q)) => p.rx <= q.rx,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => return,
        };
        if print_next {
            let p = prints[i];
            i += 1;
            if p.t > end {
                return;
            }
            last = p.p;
            if ext.is_none_or(|e| d * (p.p - e) > 0) {
                (ext, ext_rx, ext_t) = (Some(p.p), p.rx, p.t);
                armed_back = true;
            }
            five_heard |= at(p.p, five, d);
            let e = ext.unwrap_or(p.p);
            if at(e, five, d) && at(p.p, e - d * (e / 50), -d) {
                return; // the bounce is heard: no quote signal goes before it any more
            }
            if p.t - ext_t > WING_MS {
                return;
            }
            continue;
        }
        let q = quotes[j];
        j += 1;
        if q.t > end {
            return;
        }
        let Some(e) = ext else { continue };
        let _ = ext_rx;
        let kind_back = at(e, five, d);
        let (kind, level, w) = if kind_back { ("back", e - d * (e / 50), -d) } else { ("five", five, d) };
        if !kind_back && five_heard {
            continue;
        }
        let price = side(&q, w, both);
        let shows = at(price, level, w);
        let armed = if kind_back { &mut armed_back } else { &mut armed_five };
        if !shows {
            *armed = true;
            continue;
        }
        if !*armed {
            continue;
        }
        *armed = false;
        // what is heard within 50 ms after
        let confirm = prints[i..]
            .iter()
            .take_while(|p| p.rx <= q.rx + CONFIRM_US)
            .find(|p| at(p.p, level, w));
        let fired = if kind_back { &mut fired_back } else { &mut fired_five };
        out.push(Fire {
            kind,
            both,
            confirmed: confirm.is_some(),
            first: !*fired,
            from_last: bps(price, last),
            from_confirm: confirm.map_or(f64::NAN, |c| bps(price, c.p)),
            crowd: crowd_at(q.t) > CROWD,
        });
        *fired = true;
    }
}

fn stick(s: &Stick, prints: &[Print], quotes: &[Quote], news: &HashMap<i64, [i64; 2]>, out: &mut Out) {
    let d = s.d;
    out.sticks += 1;
    // exchange order: the prints are one stream, arrival keeps it
    let from = prints.partition_point(|p| p.t < s.t0);
    let five = s.r + d * (s.r / 20);
    let (mut ext, mut ext_i) = (None::<i64>, 0);
    let mut back = None;
    let mut first_five = None;
    for (i, x) in prints.iter().enumerate().skip(from) {
        if ext.is_none_or(|e| d * (x.p - e) > 0) {
            (ext, ext_i) = (Some(x.p), i);
        }
        let e = ext.unwrap_or(x.p);
        if x.t - prints[ext_i].t > WING_MS || x.t > s.t0 + WING_MS {
            break;
        }
        if first_five.is_none() && at(x.p, five, d) {
            first_five = Some(i);
        }
        if at(e, five, d) && at(x.p, e - d * (e / 50), -d) {
            back = Some((i, e, ext_i));
            break;
        }
    }
    let Some(first_five) = first_five else { return };
    out.qualified += 1;
    let crowd_at = |t: i64| prints.partition_point(|p| p.t <= t) - prints.partition_point(|p| p.t <= t - 10);
    let mut events = vec![("five", first_five, five, d, s.t0)];
    if let Some((i, e, ei)) = back {
        out.bounced += 1;
        events.push(("ext", ei, e, d, s.t0));
        // before the extreme's own ms the book stood below it: those quotes show nothing of the bounce
        events.push(("back", i, e - d * (e / 50), -d, prints[ei].t));
    }
    for (kind, i, level, w, after_t) in events {
        let p = prints[i];
        let lead = [false, true].map(|both| {
            let start = quotes.partition_point(|q| q.rx < p.rx - CONFIRM_US);
            quotes[start..]
                .iter()
                .take_while(|q| q.rx <= p.rx + 1_000_000)
                .find(|q| q.t >= after_t && at(side(q, w, both), level, w))
                .map(|q| (p.rx - q.rx, p.t - q.t, p.e - q.e))
        });
        let tens = crowd_at(p.t);
        out.rows.push(Row {
            coin: s.coin.clone(),
            t: p.t,
            kind,
            long: d < 0,
            crowd: tens > CROWD,
            late: news.get(&p.e.div_euclid(1_000)).is_some_and(|n| n[0] > LATE_US || n[1] > LATE_US),
            tens,
            lead,
        });
    }
    for both in [false, true] {
        signals(s, prints, quotes, both, &crowd_at, &mut out.fires);
    }
}

fn coin(dir: &str, name: &str, sticks: &[Stick], out: &mut Out) {
    // one coin's minutes, every window once
    let mut minutes = BTreeSet::new();
    for s in sticks {
        minutes.extend((s.t0 - 10_000) / 60_000..=(s.t0 + 61_000) / 60_000);
    }
    let (prints, quotes, missing) = load(dir, name, &minutes);
    out.missing += missing;
    let mut news: BTreeMap<i64, [Vec<i64>; 2]> = BTreeMap::new();
    let mut sec_bytes: BTreeMap<i64, [u64; 2]> = BTreeMap::new();
    for (k, it) in [
        prints.iter().map(|p| (p.e, p.rx, p.bytes)).collect::<Vec<_>>(),
        quotes.iter().map(|q| (q.e, q.rx, q.bytes)).collect::<Vec<_>>(),
    ]
    .iter()
    .enumerate()
    {
        for &(e, rx, b) in it {
            let sec = e.div_euclid(1_000);
            news.entry(sec).or_default()[k].push(rx - e * 1_000);
            sec_bytes.entry(sec).or_default()[k] += u64::from(b);
            out.news[k].push(rx - e * 1_000);
            out.n[k] += 1;
            out.bytes[k] += u64::from(b);
        }
    }
    for v in sec_bytes.values() {
        out.sec_bytes[0].push(v[0]);
        out.sec_bytes[1].push(v[1]);
    }
    let news: HashMap<i64, [i64; 2]> = news
        .into_iter()
        .map(|(s, [a, b])| (s, [median(a), median(b)]))
        .collect();
    // neighbours in the order of arrival: does the exchange's E go back?
    let (mut i, mut j) = (0, 0);
    let mut prev: Option<(usize, i64, i64)> = None;
    while i < prints.len() || j < quotes.len() {
        let take_print = j >= quotes.len() || (i < prints.len() && prints[i].rx <= quotes[j].rx);
        let (k, e, rx) = if take_print {
            i += 1;
            (0, prints[i - 1].e, prints[i - 1].rx)
        } else {
            j += 1;
            (1, quotes[j - 1].e, quotes[j - 1].rx)
        };
        if let Some((pk, pe, prx)) = prev {
            if rx - prx < 1_000_000 {
                let slot = if pk == k { k } else { 2 };
                out.back[slot][0] += u64::from(pe - e > 2);
                out.back[slot][1] += 1;
            }
        }
        prev = Some((k, e, rx));
    }
    for s in sticks {
        stick(s, &prints, &quotes, &news, out);
    }
}

fn q(v: &[i64], p: f64) -> i64 {
    v.get(((v.len().max(1) - 1) as f64 * p).round() as usize).copied().unwrap_or(0)
}

fn lead_line(rows: &[&Row], k: usize) -> String {
    let mut v: Vec<i64> = rows.iter().filter_map(|r| r.lead[k].map(|l| l.0)).collect();
    let none = rows.len() - v.len();
    if v.is_empty() {
        return format!("| {} | - | - | - | - | - | - | - | {none} |", rows.len());
    }
    v.sort_unstable();
    let over = |us: i64| 100.0 * v.iter().filter(|&&x| x > us).count() as f64 / rows.len() as f64;
    let print_first = 100.0 * v.iter().filter(|&&x| x < -1_000).count() as f64 / rows.len() as f64;
    let ms = |us: i64| us as f64 / 1_000.0;
    format!(
        "| {} | {:.2} | {:.2} | {:.2} | {:.0} | {:.0} | {:.0} | {print_first:.0} | {none} |",
        rows.len(),
        ms(q(&v, 0.1)),
        ms(q(&v, 0.5)),
        ms(q(&v, 0.9)),
        over(1_000),
        over(2_000),
        over(4_000)
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (dir, marks, outdir) = (args[1].clone(), &args[2], &args[3]);
    // the nine days the raw minutes were cut for; 1 January 2027 and later is not read
    let days = 20_759..=20_767;
    let text_ = std::fs::read_to_string(marks).expect("marks");
    let mut lines = text_.lines();
    let head: Vec<&str> = lines.next().expect("head").split('\t').collect();
    let col = |n: &str| head.iter().position(|h| *h == n).expect("column");
    let (c, sd, t0, r, status) = (col("coin"), col("sd"), col("t0"), col("ref"), col("status"));
    let mut by_coin: BTreeMap<String, Vec<Stick>> = BTreeMap::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let t: i64 = f[t0].parse().expect("t0");
        if f[status] != "ok" || f[c] == "LYNUSDT" || !days.contains(&t.div_euclid(86_400_000)) {
            continue;
        }
        by_coin.entry(f[c].to_string()).or_default().push(Stick {
            coin: f[c].to_string(),
            d: -f[sd].parse::<i64>().expect("sd"),
            t0: t,
            r: e8(f[r]).expect("ref"),
        });
    }
    let coins: Vec<(String, Vec<Stick>)> = by_coin.into_iter().collect();
    let next = AtomicUsize::new(0);
    let total = Mutex::new(Vec::<(usize, Out)>::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Relaxed);
                let Some((name, sticks)) = coins.get(i) else { return };
                let mut out = Out::default();
                coin(&dir, name, sticks, &mut out);
                total.lock().expect("lock").push((i, out));
            });
        }
    });
    let mut parts = total.into_inner().expect("lock");
    parts.sort_by_key(|p| p.0);
    let mut all = Out::default();
    for (_, o) in parts {
        all.sticks += o.sticks;
        all.qualified += o.qualified;
        all.bounced += o.bounced;
        all.missing += o.missing;
        all.rows.extend(o.rows);
        all.fires.extend(o.fires);
        for k in 0..2 {
            all.news[k].extend_from_slice(&o.news[k]);
            all.sec_bytes[k].extend_from_slice(&o.sec_bytes[k]);
            all.n[k] += o.n[k];
            all.bytes[k] += o.bytes[k];
        }
        for k in 0..3 {
            all.back[k][0] += o.back[k][0];
            all.back[k][1] += o.back[k][1];
        }
    }

    let mut md = String::new();
    let _ = writeln!(
        md,
        "sticks {} | reached 5 % {} | bounced 2 % {} | coins {} | minute files missing {}\n",
        all.sticks,
        all.qualified,
        all.bounced,
        coins.len(),
        all.missing
    );
    let classes: [(&str, fn(&Row) -> bool); 6] = [
        ("all", |_| true),
        ("calm", |r| !r.crowd && !r.late),
        ("crowd", |r| r.crowd),
        ("late", |r| r.late),
        ("long", |r| r.long),
        ("short", |r| !r.long),
    ];
    for (k, name) in ["either (bid or ask)", "both (bid and ask)"].iter().enumerate() {
        let _ = writeln!(md, "## Lead of the book, ms: {name}\n");
        let _ = writeln!(md, "| moment | class | n | 10 | 50 | 90 | book first >1 ms % | >2 % | >4 % | print first >1 ms % | no quote |");
        let _ = writeln!(md, "|---|---|---|---|---|---|---|---|---|---|---|");
        for kind in ["five", "ext", "back"] {
            for (class, keep) in classes {
                let rows: Vec<&Row> = all.rows.iter().filter(|r| r.kind == kind && keep(r)).collect();
                let _ = writeln!(md, "| {kind} | {class} {}", lead_line(&rows, k));
            }
        }
        md.push('\n');
    }
    let _ = writeln!(md, "## Exchange stamps of the pairs, ms (print less quote, half / 10 / 90): either\n");
    for kind in ["five", "ext", "back"] {
        for (i, what) in ["T", "E"].iter().enumerate() {
            let mut v: Vec<i64> = all
                .rows
                .iter()
                .filter(|r| r.kind == kind)
                .filter_map(|r| r.lead[0].map(|l| if i == 0 { l.1 } else { l.2 }))
                .collect();
            v.sort_unstable();
            let _ = writeln!(md, "- {kind} {what}: {} / {} / {}", q(&v, 0.5), q(&v, 0.1), q(&v, 0.9));
        }
    }
    let _ = writeln!(md, "\n## Signals of the quote that went before the print's word\n");
    let _ = writeln!(md, "| signal | quote | class | shows | unconfirmed in 50 ms % | first show unconfirmed % | sticks with one | quote from last print bps, unconfirmed half / 90 | confirmed: quote from the confirming print bps half / 90 |");
    let _ = writeln!(md, "|---|---|---|---|---|---|---|---|---|");
    for kind in ["five", "back"] {
        for both in [false, true] {
            for (class, crowd) in [("all", None), ("crowd", Some(true)), ("calm", Some(false))] {
                let v: Vec<&Fire> = all
                    .fires
                    .iter()
                    .filter(|f| f.kind == kind && f.both == both && crowd.is_none_or(|c| f.crowd == c))
                    .collect();
                let n = v.len().max(1) as f64;
                let false_ = v.iter().filter(|f| !f.confirmed).count();
                let first: Vec<&&Fire> = v.iter().filter(|f| f.first).collect();
                let first_false = first.iter().filter(|f| !f.confirmed).count();
                let quant = |mut x: Vec<f64>, p: f64| {
                    x.sort_by(f64::total_cmp);
                    x.get(((x.len().max(1) - 1) as f64 * p).round() as usize).copied().unwrap_or(f64::NAN)
                };
                let un: Vec<f64> = v.iter().filter(|f| !f.confirmed).map(|f| f.from_last).collect();
                let yes: Vec<f64> = v.iter().filter(|f| f.confirmed).map(|f| f.from_confirm).collect();
                let _ = writeln!(
                    md,
                    "| {kind} | {} | {class} | {} | {:.0} | {:.0} | {} | {:.0} / {:.0} | {:.0} / {:.0} |",
                    if both { "both" } else { "either" },
                    v.len(),
                    100.0 * false_ as f64 / n,
                    100.0 * first_false as f64 / first.len().max(1) as f64,
                    first.len(),
                    quant(un.clone(), 0.5),
                    quant(un, 0.9),
                    quant(yes.clone(), 0.5),
                    quant(yes, 0.9)
                );
            }
        }
    }
    let _ = writeln!(md, "\n## The two streams on the tape\n");
    for (k, name) in ["trade", "bookTicker"].iter().enumerate() {
        all.news[k].sort_unstable();
        all.sec_bytes[k].sort_unstable();
        let v = &all.news[k];
        let s = &all.sec_bytes[k];
        let _ = writeln!(
            md,
            "- {name}: {} messages, {:.0} bytes each; arrival less E ms 10 / 50 / 90 / 99: {:.2} / {:.2} / {:.2} / {:.2}; bytes of a coin in a second 50 / 99 / most: {} / {} / {}",
            all.n[k],
            all.bytes[k] as f64 / all.n[k].max(1) as f64,
            q(v, 0.1) as f64 / 1e3,
            q(v, 0.5) as f64 / 1e3,
            q(v, 0.9) as f64 / 1e3,
            q(v, 0.99) as f64 / 1e3,
            s.get(s.len() / 2).copied().unwrap_or(0),
            s.get(((s.len().max(1) - 1) as f64 * 0.99) as usize).copied().unwrap_or(0),
            s.last().copied().unwrap_or(0)
        );
    }
    for (k, name) in ["print after print", "quote after quote", "across the two"].iter().enumerate() {
        let [b, n] = all.back[k];
        let _ = writeln!(md, "- E goes back by over 2 ms in arrival order, {name}: {:.3} % of {n}", 100.0 * b as f64 / n.max(1) as f64);
    }
    std::fs::create_dir_all(outdir).expect("out dir");
    std::fs::write(format!("{outdir}/tables.md"), &md).expect("write");
    let mut tsv = "coin\tt_ms\tmoment\tside\tcrowd\tlate\tprints_10ms\tlead_either_us\tlead_both_us\n".to_string();
    for r in &all.rows {
        let l = |k: usize| r.lead[k].map_or_else(String::new, |l| l.0.to_string());
        let _ = writeln!(
            tsv,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.coin,
            r.t,
            r.kind,
            if r.long { "long" } else { "short" },
            u8::from(r.crowd),
            u8::from(r.late),
            r.tens,
            l(0),
            l(1)
        );
    }
    std::fs::write(format!("{outdir}/moments.tsv"), tsv).expect("write");
    print!("{md}");
}
