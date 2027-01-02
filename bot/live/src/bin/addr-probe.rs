//! TK-1129: which of the exchange's addresses, or which single connection to one of them, is the quickest. Public data only:
//! no key, no order.
//!
//! `addr-probe feed --out FILE --minutes M` holds a connection to every address of the price stream (and three more to two of
//! them), all with the same few coins, and writes each print's arrival; `addr-probe order --out FILE --minutes M` times the
//! public `ping` request on three connections to every address of the order road; `read-feed`, `read-order` and `lines` (the
//! bot's own line log) count them. Arrival: the kernel's receive stamp, this machine's clock; no exchange clock is used.

use alpha_bot_live::address::Address;
use alpha_bot_live::clock::{mono_ns, now_ns};
use alpha_bot_live::conn::Conn;
use alpha_bot_live::parse::{self, Parsed, Symbols};
use alpha_bot_live::slow::{heard, list, subscribe};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::error::Error;
use std::io::{self, BufRead, BufWriter, Write};
use std::net::SocketAddr;

type Res<T> = Result<T, Box<dyn Error>>;

const ORDER_HOST: &str = "ws-fapi.binance.com";
/// The name is asked so many times, this far apart: the server gives some of its addresses at a time.
const ASKS: usize = 30;
const ASK_EVERY_MS: u64 = 1_500;
/// Three connections more to each of so many addresses.
const DOUBLED: usize = 2;
const MORE: usize = 3;
/// The coins: ranks by the day's trades, the busiest passed over.
const PASSED: usize = 12;
const COINS: usize = 10;
/// One request of the order road each so long, all connections together: 133 a minute.
const PING_EVERY_NS: i64 = 450_000_000;
const SILENT_NS: i64 = 60_000_000_000;
/// A print is of a blow when its coin had so many in the 24 ms to it.
const BLOW: usize = 20;
const BLOW_MS: i64 = 24;

fn addresses(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    let mut all = BTreeSet::new();
    for i in 0..ASKS {
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_millis(ASK_EVERY_MS));
        }
        all.extend(alpha_bot_net::addr::resolve(host, port)?);
    }
    Ok(all.into_iter().collect())
}

struct Link {
    at: SocketAddr,
    conn: Option<Conn>,
    heard_ns: i64,
}

/// Waits up to 5 ms for any of the sockets; `true` for each that has something.
fn wait(links: &[Link]) -> Vec<bool> {
    let mut fds: Vec<libc::pollfd> = links
        .iter()
        .map(|l| libc::pollfd {
            fd: l.conn.as_ref().map_or(-1, Conn::fd),
            events: libc::POLLIN,
            revents: 0,
        })
        .collect();
    // SAFETY: the array is live and as long as said.
    unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, 5) };
    fds.iter().map(|f| f.revents != 0).collect()
}

fn coins(address: &Address) -> Res<Vec<(String, u64)>> {
    let names = heard(&list(address)?);
    let body = address.rest()?.ok("/fapi/v1/ticker/24hr")?;
    let v: serde_json::Value = serde_json::from_slice(&body)?;
    let trades: HashMap<&str, u64> = v
        .as_array()
        .ok_or("the day's figures are not a list")?
        .iter()
        .filter_map(|t| Some((t["symbol"].as_str()?, t["count"].as_u64()?)))
        .collect();
    let mut out: Vec<(String, u64)> = names
        .into_iter()
        .filter(|n| n != "BTCUSDT" && n != "ETHUSDT")
        .map(|n| {
            let count = trades.get(n.as_str()).copied().unwrap_or(0);
            (n, count)
        })
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Ok(out.into_iter().skip(PASSED).take(COINS).collect())
}

fn open_feed(address: &Address, at: SocketAddr, names: &[String]) -> io::Result<Conn> {
    let mut c = Conn::open_at(
        at,
        &address.stream.0,
        "/public/stream",
        address.tls.clone(),
        true,
    )?;
    subscribe(&mut c, names)?;
    Ok(c)
}

fn feed(out: &str, minutes: u64) -> Res<()> {
    let address = Address::binance()?;
    let picked = coins(&address)?;
    let names: Vec<String> = picked.iter().map(|c| c.0.clone()).collect();
    let mut sym = Symbols::default();
    for n in &names {
        sym.insert(n.as_bytes()).ok_or("too many coins")?;
    }
    let mut at = addresses(&address.stream.0, address.stream.1)?;
    let more: Vec<SocketAddr> = at
        .iter()
        .take(DOUBLED)
        .flat_map(|&a| std::iter::repeat_n(a, MORE))
        .collect();
    at.extend(more);
    let mut w = BufWriter::new(std::fs::File::create(out)?);
    writeln!(w, "# coins (trades of the day): {picked:?}")?;
    let mut links = Vec::new();
    for (i, &a) in at.iter().enumerate() {
        writeln!(w, "# link {i} {a}")?;
        let conn = open_feed(&address, a, &names)
            .map_err(|e| eprintln!("link {i} {a}: {e}"))
            .ok();
        links.push(Link {
            at: a,
            conn,
            heard_ns: mono_ns(),
        });
    }
    // what waited while the later connections were made is no arrival: drain it, then count
    let settle = mono_ns() + 3_000_000_000;
    while mono_ns() < settle {
        for l in &mut links {
            if let Some(c) = l.conn.as_mut() {
                while c.poll(|_, _| {}).unwrap_or(false) {}
            }
        }
    }
    for l in &mut links {
        l.heard_ns = mono_ns();
    }
    let started = mono_ns();
    let mut flushed = started;
    while mono_ns() - started < minutes as i64 * 60_000_000_000 {
        let ready = wait(&links);
        let now = mono_ns();
        for (i, (l, ready)) in links.iter_mut().zip(ready).enumerate() {
            let Some(c) = l.conn.as_mut() else { continue };
            let mut lost = (now - l.heard_ns > SILENT_NS).then(|| "silent".to_string());
            let mut rows = Vec::new();
            while ready && lost.is_none() {
                let came = c.poll(|p, s| {
                    if let Parsed::Trade(t) = parse::frame(p, &sym) {
                        rows.push((t.coin, t.id, t.t_ms, s.rx_ns));
                    }
                });
                match came {
                    Ok(true) => l.heard_ns = now,
                    Ok(false) => break,
                    Err(e) => lost = Some(e.to_string()),
                }
            }
            for (coin, id, t_ms, rx) in rows {
                writeln!(w, "{i},{coin},{id},{t_ms},{rx}")?;
            }
            if let Some(why) = lost {
                writeln!(w, "# {} link {i} lost: {why}", now_ns())?;
                // the others wait meanwhile: their prints of this time carry a late stamp, and are left out by the reader
                l.conn = open_feed(&address, l.at, &names)
                    .map_err(|e| eprintln!("link {i}: {e}"))
                    .ok();
                l.heard_ns = mono_ns();
                writeln!(w, "# {} link {i} back", now_ns())?;
            }
        }
        if now - flushed > 1_000_000_000 {
            w.flush()?;
            flushed = now;
        }
    }
    w.flush()?;
    Ok(())
}

fn order(out: &str, minutes: u64) -> Res<()> {
    let tls = Address::binance()?.tls;
    let at = addresses(ORDER_HOST, 443)?;
    let mut w = BufWriter::new(std::fs::File::create(out)?);
    let mut links = Vec::new();
    for (i, &a) in at.iter().flat_map(|a| [a; MORE]).enumerate() {
        writeln!(w, "# link {i} {a}")?;
        let conn = Conn::open_at(a, ORDER_HOST, "/ws-fapi/v1", tls.clone(), true)
            .map_err(|e| eprintln!("link {i} {a}: {e}"))
            .ok();
        links.push(Link {
            at: a,
            conn,
            heard_ns: mono_ns(),
        });
    }
    let count = links.len();
    if count == 0 {
        return Err("no address".into());
    }
    let started = mono_ns();
    let (mut due, mut turn, mut n) = (started, 0usize, 0u64);
    // by request id: the link and the time it left
    let mut open: HashMap<u64, (usize, i64)> = HashMap::new();
    let mut weight = 0u64;
    while mono_ns() - started < minutes as i64 * 60_000_000_000 {
        if mono_ns() >= due {
            due += PING_EVERY_NS;
            // each round starts one link later, so that no link always follows the same
            let i = (turn + turn / count) % count;
            turn += 1;
            if let Some(c) = links.get_mut(i).and_then(|l| l.conn.as_mut()) {
                n += 1;
                let text = format!("{{\"id\":\"{n}\",\"method\":\"ping\"}}");
                let sent = now_ns();
                match c.send_text(&text) {
                    Ok(()) => {
                        open.insert(n, (i, sent));
                    }
                    Err(e) => eprintln!("link {i}: {e}"),
                }
            }
        }
        let ready = wait(&links);
        for (i, (l, ready)) in links.iter_mut().zip(ready).enumerate() {
            let Some(c) = l.conn.as_mut() else { continue };
            let mut lost = None;
            let mut came_back = Vec::new();
            while ready && lost.is_none() {
                match c.poll(|p, s| came_back.push((p.to_vec(), s.rx_ns))) {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(e) => lost = Some(e.to_string()),
                }
            }
            for (p, rx) in came_back {
                let v: serde_json::Value = serde_json::from_slice(&p).unwrap_or_default();
                if v["status"].as_u64() != Some(200) {
                    writeln!(w, "# link {i}: {}", String::from_utf8_lossy(&p))?;
                }
                let used = v["rateLimits"][0]["count"].as_u64().unwrap_or(0);
                weight = weight.max(used);
                let id = v["id"].as_str().and_then(|s| s.parse::<u64>().ok());
                if let Some((to, sent)) = id.and_then(|id| open.remove(&id)) {
                    writeln!(w, "{to},{sent},{}", rx - sent)?;
                }
            }
            if let Some(why) = lost {
                writeln!(w, "# {} link {i} lost: {why}", now_ns())?;
                l.conn = Conn::open_at(l.at, ORDER_HOST, "/ws-fapi/v1", tls.clone(), true).ok();
            }
        }
        w.flush()?;
    }
    writeln!(
        w,
        "# the exchange's count of our weight, highest in a minute: {weight}"
    )?;
    w.flush()?;
    Ok(())
}

/// The value `pct` of a hundred are at or under.
fn at_pct(sorted: &[f64], pct: usize) -> f64 {
    let i = (sorted.len() * pct).div_ceil(100).saturating_sub(1);
    sorted.get(i).copied().unwrap_or(f64::NAN)
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// The links' addresses, as the file's head says.
fn link_line(line: &str, at: &mut Vec<String>) {
    if let Some(rest) = line.strip_prefix("# link ") {
        if let Some((i, a)) = rest.split_once(' ') {
            if i.parse() == Ok(at.len()) {
                at.push(a.to_string());
            }
        }
    }
}

/// (coin, id) -> T and the arrivals by link.
type Seen = BTreeMap<(u16, u64), (i64, Vec<(usize, i64)>)>;

/// Two addresses and the line number of the first: by hour, (late of the first less the second, the first's share of firsts).
type Pairs = BTreeMap<(String, String, u32), BTreeMap<String, Vec<(f64, f64)>>>;

/// One print as every link had it: ms after the earliest.
struct Print {
    /// ns since the first print of the file.
    at: i64,
    late: Vec<f64>,
    blow: bool,
}

fn read_prints(input: impl BufRead, out: &mut impl Write) -> Res<(Vec<String>, Vec<Print>)> {
    let mut at = Vec::new();
    let mut seen = Seen::new();
    let mut gaps: Vec<(i64, i64)> = Vec::new();
    for line in input.lines() {
        let line = line?;
        if line.starts_with('#') {
            link_line(&line, &mut at);
            if line.contains(" lost: ") || line.ends_with(" back") {
                writeln!(out, "{line}")?;
                let ns = line.split(' ').nth(1).and_then(|s| s.parse::<i64>().ok());
                if let Some(ns) = ns {
                    gaps.push((ns - 1_000_000_000, ns + 1_000_000_000));
                }
            }
            if line.starts_with("# coins") {
                writeln!(out, "{line}")?;
            }
            continue;
        }
        let f: Vec<i64> = line.split(',').filter_map(|v| v.parse().ok()).collect();
        let [link, coin, id, t_ms, rx] = f[..] else {
            continue;
        };
        let e = seen
            .entry((coin as u16, id as u64))
            .or_insert((t_ms, Vec::new()));
        e.1.push((link as usize, rx));
    }
    let n = at.len();
    // a print's blow: its coin's prints, in the order of the ids, within 24 ms back
    let times: Vec<((u16, u64), i64)> = seen.iter().map(|(k, v)| (*k, v.0)).collect();
    let mut blows = BTreeSet::new();
    let mut back = 0;
    for (i, &((coin, id), t)) in times.iter().enumerate() {
        while times
            .get(back)
            .is_some_and(|&((c, _), u)| c != coin || t - u > BLOW_MS)
        {
            back += 1;
        }
        if i + 1 - back >= BLOW {
            blows.insert((coin, id));
        }
    }
    let first = seen
        .values()
        .flat_map(|v| v.1.iter().map(|a| a.1))
        .min()
        .unwrap_or(0);
    let mut prints = Vec::new();
    let mut partial = 0u64;
    for (key, (_, arrivals)) in &seen {
        let mut late = vec![f64::NAN; n];
        let earliest = arrivals.iter().map(|a| a.1).min().unwrap_or(0);
        for &(link, rx) in arrivals {
            if let Some(v) = late.get_mut(link) {
                *v = (rx - earliest) as f64 / 1e6;
            }
        }
        let in_gap = gaps.iter().any(|g| earliest >= g.0 && earliest <= g.1);
        if late.iter().any(|v| v.is_nan()) || in_gap {
            partial += 1;
            continue;
        }
        prints.push(Print {
            at: earliest - first,
            late,
            blow: blows.contains(key),
        });
    }
    prints.sort_by_key(|p| p.at);
    writeln!(
        out,
        "links {n}, prints heard by all {}, left out (not by all, or beside a reconnect) {partial}, of a blow {}",
        prints.len(),
        prints.iter().filter(|p| p.blow).count()
    )?;
    Ok((at, prints))
}

/// The lateness of the first copy among the links `of`, each print.
fn first_of(prints: &[&Print], of: &[usize]) -> Vec<f64> {
    prints
        .iter()
        .map(|p| {
            of.iter()
                .filter_map(|&i| p.late.get(i).copied())
                .fold(f64::INFINITY, f64::min)
        })
        .collect()
}

fn figures(v: Vec<f64>) -> [f64; 3] {
    let m = mean(&v);
    let v = sorted(v);
    [m, at_pct(&v, 50), at_pct(&v, 90)]
}

/// What the bot holds: two connections on two different addresses, any of them. Mean of the three figures over every such pair.
fn any_two(prints: &[&Print], at: &[String]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    let mut pairs = 0.0;
    for (i, a) in at.iter().enumerate() {
        for (j, b) in at.iter().enumerate().skip(i + 1) {
            if a == b {
                continue;
            }
            let f = figures(first_of(prints, &[i, j]));
            for (s, v) in sum.iter_mut().zip(f) {
                *s += v;
            }
            pairs += 1.0;
        }
    }
    sum.map(|s| s / pairs)
}

/// The K quickest links by the mean lateness of `prints`: chosen one at a time for what each adds to those already held.
fn best(prints: &[&Print], links: usize, k: usize) -> Vec<usize> {
    let mut held = Vec::new();
    for _ in 0..k {
        let next = (0..links)
            .filter(|i| !held.contains(i))
            .map(|i| {
                let mut of = held.clone();
                of.push(i);
                (mean(&first_of(prints, &of)), i)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, i)) = next {
            held.push(i);
        }
    }
    held
}

/// Random draws of links, the same on every run.
const DRAWS: usize = 500;

/// `m` different links of `n`.
fn draw(state: &mut u64, n: usize, m: usize) -> Vec<usize> {
    let mut of: Vec<usize> = (0..n).collect();
    let mut out = Vec::with_capacity(m);
    while out.len() < m && !of.is_empty() {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        out.push(of.swap_remove((*state >> 33) as usize % of.len()));
    }
    out
}

/// The three figures of the first copy, mean over the draws: `pick` chooses the links of a draw.
fn over_draws(prints: &[&Print], mut pick: impl FnMut() -> Vec<usize>) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for _ in 0..DRAWS {
        let f = figures(first_of(prints, &pick()));
        for (s, v) in sum.iter_mut().zip(f) {
            *s += v;
        }
    }
    sum.map(|s| s / DRAWS as f64)
}

fn read_feed(input: impl BufRead, out: &mut impl Write) -> Res<()> {
    let (at, prints) = read_prints(input, out)?;
    let n = at.len();
    let end = prints.last().map_or(0, |p| p.at);
    let five = 300_000_000_000;
    let all: Vec<&Print> = prints.iter().collect();
    let blow: Vec<&Print> = prints.iter().filter(|p| p.blow).collect();
    let early: Vec<&Print> = prints.iter().filter(|p| p.at < five).collect();
    let last: Vec<&Print> = prints.iter().filter(|p| p.at > end - five).collect();
    writeln!(out, "\nms after the earliest copy")?;
    writeln!(
        out,
        "| link | address | mean | p50 | p90 | first, % | blow mean | first 5 min p50 / mean | last 5 min p50 / mean |"
    )?;
    writeln!(out, "|---|---|---|---|---|---|---|---|---|")?;
    for (i, a) in at.iter().enumerate() {
        let [m, p50, p90] = figures(first_of(&all, &[i]));
        let firsts = first_of(&all, &[i]).iter().filter(|&&v| v == 0.0).count();
        let [bm, ..] = figures(first_of(&blow, &[i]));
        let [em, e50, _] = figures(first_of(&early, &[i]));
        let [lm, l50, _] = figures(first_of(&last, &[i]));
        writeln!(
            out,
            "| {i} | {a} | {m:.3} | {p50:.3} | {p90:.3} | {:.1} | {bm:.3} | {e50:.3} / {em:.3} | {l50:.3} / {lm:.3} |",
            100.0 * firsts as f64 / all.len() as f64
        )?;
    }
    // choose on the first minutes, count on the rest
    for choose in [2, 5] {
        let cut = choose * 60_000_000_000;
        let seen: Vec<&Print> = prints.iter().filter(|p| p.at < cut).collect();
        let rest: Vec<&Print> = prints.iter().filter(|p| p.at >= cut).collect();
        let rest_blow: Vec<&Print> = rest.iter().copied().filter(|p| p.blow).collect();
        writeln!(
            out,
            "\nchosen on the first {choose} min, counted on the rest ({} prints, {} of a blow); ms after the earliest of all {n}: mean / p50 / p90",
            rest.len(),
            rest_blow.len()
        )?;
        let row = |f: [f64; 3]| format!("{:.3} / {:.3} / {:.3}", f[0], f[1], f[2]);
        writeln!(
            out,
            "any two on different addresses: {} · blow {}",
            row(any_two(&rest, &at)),
            row(any_two(&rest_blow, &at))
        )?;
        for k in [1, 2, 3, 4, 6] {
            let held = best(&seen, n, k);
            writeln!(
                out,
                "best {k} {held:?}: {} · blow {}",
                row(figures(first_of(&rest, &held))),
                row(figures(first_of(&rest_blow, &held)))
            )?;
        }
        // what more copies give by themselves, and what a choice among a few opened gives
        let mut state = 1;
        for k in [1, 2, 3, 4, 6] {
            let f = over_draws(&rest, || draw(&mut state, n, k));
            let b = over_draws(&rest_blow, || draw(&mut state, n, k));
            writeln!(out, "any {k}, unchosen: {} · blow {}", row(f), row(b))?;
        }
        for (open, keep) in [(4, 2), (6, 2), (8, 2), (12, 2), (8, 3)] {
            let mut kept = |rest: &[&Print]| {
                over_draws(rest, || {
                    let of = draw(&mut state, n, open);
                    let on: Vec<Print> = seen
                        .iter()
                        .map(|p| Print {
                            at: p.at,
                            late: of.iter().filter_map(|&i| p.late.get(i).copied()).collect(),
                            blow: p.blow,
                        })
                        .collect();
                    let on: Vec<&Print> = on.iter().collect();
                    let held = best(&on, of.len(), keep);
                    held.iter().filter_map(|&i| of.get(i).copied()).collect()
                })
            };
            let (f, b) = (kept(&rest), kept(&rest_blow));
            writeln!(
                out,
                "open {open}, keep {keep}: {} · blow {}",
                row(f),
                row(b)
            )?;
        }
    }
    Ok(())
}

fn read_order(input: impl BufRead, out: &mut impl Write) -> Res<()> {
    let mut at = Vec::new();
    // link -> (sent ns, round trip ms)
    let mut by: BTreeMap<usize, Vec<(i64, f64)>> = BTreeMap::new();
    for line in input.lines() {
        let line = line?;
        if line.starts_with('#') {
            link_line(&line, &mut at);
            if !line.starts_with("# link ") || line.contains("lost") {
                writeln!(out, "{line}")?;
            }
            continue;
        }
        let f: Vec<i64> = line.split(',').filter_map(|v| v.parse().ok()).collect();
        if let [link, sent, rtt] = f[..] {
            by.entry(link as usize)
                .or_default()
                .push((sent, rtt as f64 / 1e6));
        }
    }
    let first = by.values().flatten().map(|v| v.0).min().unwrap_or(0);
    let part = |v: &[(i64, f64)], w: i64| {
        let of = v.iter().filter(|s| (s.0 - first) / 300_000_000_000 == w);
        at_pct(&sorted(of.map(|s| s.1).collect()), 50)
    };
    writeln!(out, "\nround trip of `ping`, ms")?;
    writeln!(
        out,
        "| link | address | n | least | p50 | p90 | p50 min 0-5 | 5-10 | 10-15 |"
    )?;
    writeln!(out, "|---|---|---|---|---|---|---|---|---|")?;
    for (&i, v) in &by {
        let s = sorted(v.iter().map(|s| s.1).collect());
        writeln!(
            out,
            "| {i} | {} | {} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} |",
            at.get(i).map_or("", String::as_str),
            s.len(),
            at_pct(&s, 0),
            at_pct(&s, 50),
            at_pct(&s, 90),
            part(v, 0),
            part(v, 1),
            part(v, 2),
        )?;
    }
    Ok(())
}

/// A second of the bot's line log: line -> (address, late p50, prints, first share).
type Second = BTreeMap<u32, (String, f64, u64, f64)>;

fn read_lines(files: &[String], out: &mut impl Write) -> Res<()> {
    let mut seconds: BTreeMap<(usize, String), Second> = BTreeMap::new();
    let mut listen = BTreeSet::new();
    for (day, file) in files.iter().enumerate() {
        for line in io::BufReader::new(std::fs::File::open(file)?).lines() {
            let line = line?;
            let f: Vec<&str> = line.split('\t').collect();
            let col = |i: usize| f.get(i).copied().unwrap_or("");
            let (Ok(l), Ok(prints), Ok(late)) = (
                col(1).parse::<u32>(),
                col(4).parse::<u64>(),
                col(8).parse::<f64>(),
            ) else {
                continue;
            };
            if prints == 0 {
                continue;
            }
            listen.insert(format!("{} {}", l, col(2)));
            let share = col(6).parse().unwrap_or(f64::NAN);
            seconds
                .entry((day, col(0).to_string()))
                .or_default()
                .insert(l, (col(3).to_string(), late, prints, share));
        }
    }
    let mut pairs = Pairs::new();
    let (mut both, mut used) = (0u64, 0u64);
    for ((day, time), s) in &seconds {
        let mut it = s.iter();
        let (Some(a), Some(b)) = (it.next(), it.next()) else {
            continue;
        };
        both += 1;
        let ((la, a), (lb, b)) = (a, b);
        if a.2 >= 3_000 || b.2 >= 3_000 || a.0 == b.0 {
            continue;
        }
        used += 1;
        let (la, a, b) = if a.0 < b.0 { (*la, a, b) } else { (*lb, b, a) };
        let hour = format!("{day}/{}", time.get(..2).unwrap_or(""));
        pairs
            .entry((a.0.clone(), b.0.clone(), la))
            .or_default()
            .entry(hour)
            .or_default()
            .push((a.1 - b.1, a.3));
    }
    writeln!(
        out,
        "lines: {listen:?}\nseconds with two lines {both}, under 3 000 prints and on two addresses {used}"
    )?;
    writeln!(
        out,
        "late p50 of the first address less the second's, ms; hours with 300 seconds and more\n\
         | pair (first's line) | seconds | q1 | middle | q3 | mean | first's share of firsts | hourly middle: least / most | hours below 0 / above 0 / 0 |"
    )?;
    writeln!(out, "|---|---|---|---|---|---|---|---|---|")?;
    let mut hours_out = String::new();
    for ((a, b, line), hours) in &pairs {
        let all: Vec<f64> = hours.values().flatten().map(|v| v.0).collect();
        if all.len() < 300 {
            continue;
        }
        let shares: Vec<f64> = hours
            .values()
            .flatten()
            .map(|v| v.1)
            .filter(|v| !v.is_nan())
            .collect();
        let middles: Vec<(&String, f64, usize)> = hours
            .iter()
            .filter(|(_, v)| v.len() >= 300)
            .map(|(h, v)| {
                let d = sorted(v.iter().map(|v| v.0).collect());
                (h, at_pct(&d, 50), v.len())
            })
            .collect();
        let m = sorted(middles.iter().map(|m| m.1).collect());
        let (m_all, s) = (mean(&all), all.len());
        let all = sorted(all);
        writeln!(
            out,
            "| {a} - {b} (line {line}) | {s} | {:.2} | {:.2} | {:.2} | {m_all:.3} | {:.3} | {:.2} / {:.2} | {} / {} / {} |",
            at_pct(&all, 25),
            at_pct(&all, 50),
            at_pct(&all, 75),
            mean(&shares),
            at_pct(&m, 0),
            at_pct(&m, 100),
            m.iter().filter(|&&v| v < 0.0).count(),
            m.iter().filter(|&&v| v > 0.0).count(),
            m.iter().filter(|&&v| v == 0.0).count(),
        )?;
        for (h, middle, n) in middles {
            hours_out.push_str(&format!(
                "{a} - {b} (line {line}) day/hour {h}: {middle:.2} ({n})\n"
            ));
        }
    }
    writeln!(out, "\n{hours_out}")?;
    Ok(())
}

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.get(at + 1)
    };
    let input = || -> Res<io::BufReader<std::fs::File>> {
        let file = args.get(1).ok_or("a file")?;
        Ok(io::BufReader::new(std::fs::File::open(file)?))
    };
    let mut out = io::stdout().lock();
    let minutes = after("--minutes").map_or(Ok(15), |m| m.parse())?;
    match args.first().map(String::as_str) {
        Some("feed") => feed(after("--out").ok_or("--out FILE")?, minutes),
        Some("order") => order(after("--out").ok_or("--out FILE")?, minutes),
        Some("read-feed") => read_feed(input()?, &mut out),
        Some("read-order") => read_order(input()?, &mut out),
        Some("lines") => read_lines(args.get(1..).unwrap_or(&[]), &mut out),
        _ => Err("addr-probe feed|order --out FILE [--minutes M] | read-feed|read-order FILE | lines FILE...".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_copy_and_the_best_links() {
        let csv = "# link 0 a:1\n# link 1 b:1\n# link 2 b:1\n\
                   0,0,1,1000,5000000\n1,0,1,1000,4000000\n2,0,1,1000,7000000\n\
                   0,0,2,1001,9000000\n1,0,2,1001,8000000\n";
        let mut out = Vec::new();
        let (at, prints) = read_prints(csv.as_bytes(), &mut out).unwrap();
        assert_eq!((at.len(), prints.len()), (3, 1));
        let prints: Vec<&Print> = prints.iter().collect();
        assert_eq!(first_of(&prints, &[0, 2]), [1.0]);
        assert_eq!(best(&prints, 3, 2), [1, 0]);
        // the pairs on two addresses: (0, 1) is 0 late, (0, 2) is 1
        assert_eq!(any_two(&prints, &at)[0], 0.5);
    }
}
