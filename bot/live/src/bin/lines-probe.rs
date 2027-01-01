//! TK-1129: how late the prints are on one line with every coin, and on the same coins split over several lines - all of them
//! at once, from one program, so that a burst of the market meets each. It reads the public trade feed only: no key, no order.
//!
//! `lines-probe run --out FILE [--minutes M]` listens and writes a row a second and a line (and a set of lines);
//! `lines-probe read FILE` counts the seconds. Lateness: the kernel's receive stamp of the read that brought the print, on the
//! exchange's clock, less the print's trade time `T` - the program's own slowness is not in it. `pre` is `E - T`: what the
//! exchange spent before the print was an event, the same for every line unless its doors differ.

use alpha_bot_live::address::Address;
use alpha_bot_live::clock::{mono_ns, now_ns, process_cpu_ns};
use alpha_bot_live::conn::Conn;
use alpha_bot_live::parse::{self, Parsed, Symbols};
use alpha_bot_live::slow::{list, offset, subscribe};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::io::{self, BufRead, Write};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::time::Duration;

/// The sets: a name and its lines. Our coins (the ones the bot listens to) on one line (W1), on a second such line (W2), split by
/// load over 4 and 8 lines; ALL is every contract on one line, as the bot was before.
const SETS: [(&str, usize); 5] = [("W1", 1), ("W2", 1), ("S4", 4), ("S8", 8), ("ALL", 1)];
const LINES: usize = 15;
/// Two whole copies, and two split ones: each print by the line that had it first.
const PAIRS: [(&str, usize, usize); 2] = [("W1+W2", 0, 1), ("S4+S8", 2, 3)];
/// A second is written this long after it ended: later prints of it are only counted.
const SETTLE_S: i64 = 15;
/// The first seconds are the subscriptions' own.
const SKIP_S: i64 = 20;
/// A coin without a print for this long, by the exchange's stamps, is quiet.
const QUIET_MS: i64 = 100;
const SILENT_NS: i64 = 15_000_000_000;
const OFFSET_EVERY: Duration = Duration::from_secs(600);
const READS: usize = 16;

const BTC: u8 = 1;
const QUIET: u8 = 2;
/// A coin we trade: the same prints in every set.
const OURS: u8 = 4;

const HEAD: &str = "sec,who,n,bytes,p50,p90,p99,max,btc_n,btc_p50,btc_p90,btc_p99,btc_max,\
quiet_n,quiet_p50,quiet_p90,quiet_p99,quiet_max,\
ours_n,ours_p50,ours_p90,ours_p99,ours_max,pre_p50,pre_p99,ooo,segs,rcv_space";

#[derive(Clone, Copy)]
struct Sample {
    /// The coin and the trade's id.
    key: u64,
    late_us: i32,
    pre_ms: i32,
    len: u32,
    flags: u8,
}

/// What the kernel says of a line since its last reading.
#[derive(Clone, Copy, Default)]
struct Tcp {
    /// Segments that came out of order: what the sender lost or sent again leaves them.
    ooo: u32,
    segs: u32,
    rcv_space: u32,
}

#[derive(Default)]
struct Second {
    lines: [Vec<Sample>; LINES],
    tcp: [Option<Tcp>; LINES],
}

fn tcp_info(fd: i32) -> Option<Tcp> {
    // `struct tcp_info` of linux/tcp.h: read as words, the fields by their offsets.
    let mut raw = [0u8; 232];
    let mut len = raw.len() as libc::socklen_t;
    // SAFETY: the buffer is live and as long as said.
    let r = unsafe {
        libc::getsockopt(
            fd,
            libc::IPPROTO_TCP,
            libc::TCP_INFO,
            raw.as_mut_ptr().cast(),
            &mut len,
        )
    };
    let word = |at: usize| {
        raw.get(at..at + 4)
            .and_then(|b| <[u8; 4]>::try_from(b).ok())
            .map(u32::from_ne_bytes)
    };
    if r != 0 || (len as usize) < 228 {
        return None;
    }
    Some(Tcp {
        rcv_space: word(96)?,
        segs: word(152)?,
        ooo: word(224)?,
    })
}

/// `"E":<ms>` of a frame.
fn event_ms(frame: &[u8]) -> Option<i64> {
    let at = frame.windows(4).position(|w| w == b"\"E\":")? + 4;
    let digits = frame.get(at..)?.iter().take_while(|c| c.is_ascii_digit());
    let v = digits.fold(0i64, |v, c| {
        v.saturating_mul(10) + i64::from(c.wrapping_sub(b'0'))
    });
    (v > 0).then_some(v)
}

/// The coins over `n` lines, busiest first, each to the line with the fewest trades so far: the big ones stand apart.
fn deal(busiest: &[(String, u64)], n: usize) -> Vec<Vec<String>> {
    let mut lines = vec![(0u64, Vec::new()); n];
    for (name, trades) in busiest {
        if let Some((load, names)) = lines.iter_mut().min_by_key(|(l, v)| (*l, v.len())) {
            *load += trades;
            names.push(name.clone());
        }
    }
    lines.into_iter().map(|(_, names)| names).collect()
}

/// Every contract with its trades of the last 24 hours, the busiest first, and the names our rules trade (В-175, В-356).
#[allow(clippy::type_complexity)]
fn busiest(address: &Address) -> Result<(Vec<(String, u64)>, HashSet<String>), Box<dyn Error>> {
    let contracts = list(address)?;
    let traded = contracts
        .iter()
        .filter(|c| c.crypto)
        .map(|c| c.name.clone())
        .collect();
    let names: Vec<String> = contracts.into_iter().map(|c| c.name).collect();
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
        .map(|n| {
            let count = trades.get(n.as_str()).copied().unwrap_or(0);
            (n, count)
        })
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Ok((out, traded))
}

/// Addresses of the stream's name, asked a few times: the server gives some at a time.
fn addresses(address: &Address) -> io::Result<Vec<SocketAddr>> {
    let mut all = Vec::new();
    for i in 0..5 {
        if i > 0 {
            std::thread::sleep(Duration::from_millis(1_500));
        }
        for a in alpha_bot_net::addr::resolve(&address.stream.0, address.stream.1)? {
            if !all.contains(&a) {
                all.push(a);
            }
        }
    }
    Ok(all)
}

#[derive(Clone)]
struct Plan {
    name: String,
    set: usize,
    names: Arc<Vec<String>>,
    at: SocketAddr,
}

/// A line's connection, made beside and handed over subscribed.
fn open(address: Address, plan: Plan, slot: usize, to: Sender<(usize, io::Result<Conn>)>) {
    std::thread::spawn(move || {
        let made = Conn::open_at(
            plan.at,
            &address.stream.0,
            "/public/stream",
            address.tls.clone(),
            true,
        )
        .and_then(|mut c| subscribe(&mut c, &plan.names).map(|()| c));
        if made.is_err() {
            std::thread::sleep(Duration::from_secs(5));
        }
        // the program is ending when nobody hears it
        let _ = to.send((slot, made));
    });
}

/// The coins of every line of a set.
fn groups(
    set: &str,
    n: usize,
    coins: &[(String, u64)],
    traded: &HashSet<String>,
) -> Vec<Vec<String>> {
    if set == "ALL" {
        return deal(coins, n);
    }
    let ours = coins.iter().filter(|(name, _)| traded.contains(name));
    deal(&ours.cloned().collect::<Vec<_>>(), n)
}

fn plans(
    coins: &[(String, u64)],
    traded: &HashSet<String>,
    at: &[SocketAddr],
) -> Result<Vec<Plan>, Box<dyn Error>> {
    let mut plans = Vec::new();
    let mut next = 0;
    for (set, &(name, n)) in SETS.iter().enumerate() {
        for (i, names) in groups(name, n, coins, traded).into_iter().enumerate() {
            let name = if n == 1 {
                name.to_string()
            } else {
                format!("{name}.{}", i + 1)
            };
            // the lines of one set stand on different addresses while the name has enough of them
            let at = *at.get(next % at.len().max(1)).ok_or("no address")?;
            next += 1;
            plans.push(Plan {
                name,
                set,
                names: Arc::new(names),
                at,
            });
        }
    }
    Ok(plans)
}

struct Row {
    n: usize,
    bytes: u64,
    /// (count, p50, p90, p99, max) of all, of BTC, of the quiet coins, of ours; us.
    classes: [(usize, [i32; 4]); 4],
    pre: [i32; 2],
}

/// The value `pct` of a hundred are at or under.
fn at_pct(sorted: &[i32], pct: usize) -> i32 {
    let i = (sorted.len() * pct).div_ceil(100).saturating_sub(1);
    sorted.get(i).copied().unwrap_or(0)
}

fn row(samples: &[Sample], scratch: &mut Vec<i32>) -> Row {
    let classes = [0, BTC, QUIET, OURS].map(|flag| {
        scratch.clear();
        let of = samples.iter().filter(|s| flag == 0 || s.flags & flag != 0);
        scratch.extend(of.map(|s| s.late_us));
        scratch.sort_unstable();
        (scratch.len(), [50, 90, 99, 100].map(|p| at_pct(scratch, p)))
    });
    scratch.clear();
    scratch.extend(samples.iter().map(|s| s.pre_ms));
    scratch.sort_unstable();
    Row {
        n: samples.len(),
        bytes: samples.iter().map(|s| u64::from(s.len)).sum(),
        classes,
        pre: [at_pct(scratch, 50), at_pct(scratch, 99)],
    }
}

/// Each print once, by the copy that came first.
fn first_of(copies: &mut Vec<Sample>) {
    copies.sort_unstable_by_key(|s| (s.key, s.late_us));
    copies.dedup_by_key(|s| s.key);
}

fn ms(us: i32) -> f64 {
    f64::from(us) / 1e3
}

fn write_row(w: &mut impl Write, sec: i64, who: &str, r: &Row, tcp: Option<Tcp>) -> io::Result<()> {
    write!(w, "{sec},{who},{},{}", r.n, r.bytes)?;
    for (i, (n, v)) in r.classes.iter().enumerate() {
        if i > 0 {
            write!(w, ",{n}")?;
        }
        for &us in v {
            if *n > 0 {
                write!(w, ",{:.2}", ms(us))?;
            } else {
                write!(w, ",")?;
            }
        }
    }
    write!(w, ",{},{}", r.pre[0], r.pre[1])?;
    match tcp {
        Some(t) => writeln!(w, ",{},{},{}", t.ooo, t.segs, t.rcv_space),
        None => writeln!(w, ",,,"),
    }
}

/// The rows of one second: every line, every split set joined, every pair.
fn write_second(
    w: &mut impl Write,
    sec: i64,
    s: &Second,
    plans: &[Plan],
    scratch: &mut Vec<i32>,
) -> io::Result<()> {
    let of_set = |set: usize| {
        let of = plans
            .iter()
            .zip(&s.lines)
            .filter(move |(p, _)| p.set == set);
        of.flat_map(|(_, v)| v.iter().copied())
    };
    for ((p, samples), tcp) in plans.iter().zip(&s.lines).zip(s.tcp) {
        write_row(w, sec, &p.name, &row(samples, scratch), tcp)?;
    }
    for (set, &(name, n)) in SETS.iter().enumerate() {
        if n > 1 {
            let all: Vec<Sample> = of_set(set).collect();
            write_row(w, sec, name, &row(&all, scratch), None)?;
        }
    }
    for (name, a, b) in PAIRS {
        let mut both: Vec<Sample> = of_set(a).chain(of_set(b)).collect();
        first_of(&mut both);
        write_row(w, sec, name, &row(&both, scratch), None)?;
    }
    Ok(())
}

struct Feed {
    sym: Symbols,
    btc: u16,
    /// By the coin's index: one of [`OURS`].
    ours: Vec<bool>,
    /// The exchange's clock less ours, ns.
    offset: Arc<AtomicI64>,
    /// The last print's `T` of each coin on each line.
    last: Vec<Vec<i64>>,
    seconds: BTreeMap<i64, Second>,
    /// Seconds before this one are written.
    written: i64,
    /// The first second written.
    first: i64,
    after_written: u64,
    bad: u64,
}

impl Feed {
    fn message(&mut self, line: usize, payload: &[u8], rx_ns: i64) {
        let t = match parse::frame(payload, &self.sym) {
            Parsed::Trade(t) => t,
            Parsed::Other => return,
            Parsed::Unknown | Parsed::Bad => {
                self.bad += 1;
                return;
            }
        };
        let late_ns = rx_ns + self.offset.load(Relaxed) - t.t_ms * 1_000_000;
        let Some(last) = self
            .last
            .get_mut(line)
            .and_then(|l| l.get_mut(usize::from(t.coin)))
        else {
            return;
        };
        let quiet = *last > 0 && t.t_ms - *last >= QUIET_MS;
        *last = t.t_ms.max(*last);
        let sec = t.t_ms.div_euclid(1_000);
        if sec < self.written {
            self.after_written += u64::from(sec >= self.first);
            return;
        }
        let ours = self.ours.get(usize::from(t.coin)) == Some(&true);
        let flags = (u8::from(t.coin == self.btc) * BTC)
            | (u8::from(quiet) * QUIET)
            | (u8::from(ours) * OURS);
        let sample = Sample {
            key: (u64::from(t.coin) << 48) | t.id,
            late_us: i32::try_from(late_ns / 1_000).unwrap_or(i32::MAX),
            pre_ms: event_ms(payload).map_or(0, |e| (e - t.t_ms).clamp(-1, 1 << 30) as i32),
            len: payload.len() as u32,
            flags,
        };
        if let Some(v) = self.seconds.entry(sec).or_default().lines.get_mut(line) {
            v.push(sample);
        }
    }

    fn now_s(&self) -> i64 {
        (now_ns() + self.offset.load(Relaxed)).div_euclid(1_000_000_000)
    }
}

fn run(out: &str, minutes: u64) -> Result<(), Box<dyn Error>> {
    let address = Address::binance()?;
    let (coins, traded) = busiest(&address)?;
    let at = addresses(&address)?;
    let plans = plans(&coins, &traded, &at)?;
    let mut sym = Symbols::default();
    for (name, _) in &coins {
        sym.insert(name.as_bytes()).ok_or("too many coins")?;
    }
    let btc = sym.get(b"BTCUSDT").ok_or("no BTCUSDT")?;
    let (first, rtt) = offset(&address)?;
    let clock = Arc::new(AtomicI64::new(first));
    {
        let (clock, address) = (clock.clone(), address.clone());
        std::thread::spawn(move || loop {
            std::thread::sleep(OFFSET_EVERY);
            match offset(&address) {
                Ok((o, rtt)) => {
                    eprintln!(
                        "clock offset {:.2} ms (round trip {:.2} ms)",
                        ms_of(o),
                        ms_of(rtt)
                    );
                    clock.store(o, Relaxed);
                }
                Err(e) => eprintln!("clock: {e}"),
            }
        });
    }
    let mut w = io::BufWriter::new(std::fs::File::create(out)?);
    writeln!(
        w,
        "# {} coins, {} traded, {} addresses, clock offset {:.2} ms (round trip {:.2} ms)",
        coins.len(),
        traded.len(),
        at.len(),
        ms_of(first),
        ms_of(rtt)
    )?;
    for p in &plans {
        let head: Vec<&str> = p.names.iter().take(3).map(String::as_str).collect();
        writeln!(
            w,
            "# {} {} coins at {}: {}",
            p.name,
            p.names.len(),
            p.at,
            head.join(" ")
        )?;
    }
    writeln!(w, "{HEAD}")?;

    let (to, made) = channel();
    for (slot, p) in plans.iter().enumerate() {
        open(address.clone(), p.clone(), slot, to.clone());
    }
    let mut conns: Vec<Option<Conn>> = (0..LINES).map(|_| None).collect();
    let mut heard = [0i64; LINES];
    let mut seen = [Tcp::default(); LINES];
    let mut ours = vec![false; coins.len()];
    for name in &traded {
        let at = sym.get(name.as_bytes()).map(usize::from);
        if let Some(v) = at.and_then(|c| ours.get_mut(c)) {
            *v = true;
        }
    }
    let mut feed = Feed {
        sym,
        btc,
        ours,
        offset: clock,
        last: vec![vec![0; coins.len()]; LINES],
        seconds: BTreeMap::new(),
        written: 0,
        first: 0,
        after_written: 0,
        bad: 0,
    };
    feed.first = feed.now_s() + SKIP_S;
    feed.written = feed.first;
    let started = mono_ns();
    let (mut ticked, mut minute) = (0i64, (started, process_cpu_ns()));
    let mut fds: Vec<libc::pollfd> = Vec::with_capacity(LINES);
    let mut scratch = Vec::new();
    while minutes == 0 || mono_ns() - started < minutes as i64 * 60_000_000_000 {
        while let Ok((slot, conn)) = made.try_recv() {
            match conn {
                Ok(c) => {
                    if let (Some(at), Some(h), Some(s)) =
                        (conns.get_mut(slot), heard.get_mut(slot), seen.get_mut(slot))
                    {
                        *s = tcp_info(c.fd()).unwrap_or_default();
                        *h = mono_ns();
                        *at = Some(c);
                    }
                }
                Err(e) => {
                    if let Some(p) = plans.get(slot) {
                        writeln!(w, "# {} not made: {e}", p.name)?;
                        open(address.clone(), p.clone(), slot, to.clone());
                    }
                }
            }
        }
        fds.clear();
        fds.extend(conns.iter().flatten().map(|c| libc::pollfd {
            fd: c.fd(),
            events: libc::POLLIN,
            revents: 0,
        }));
        // SAFETY: the array is live and as long as said.
        unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, 10) };
        let now = mono_ns();
        // only the sockets with something are read: a call a line at every wake was the program's cost
        let mut ready = fds.iter().map(|f| f.revents != 0);
        for (slot, (conn, h)) in conns.iter_mut().zip(heard.iter_mut()).enumerate() {
            let Some(c) = conn.as_mut() else {
                continue;
            };
            let reads = if ready.next() == Some(true) { READS } else { 0 };
            let mut lost = None;
            for _ in 0..reads {
                match c.poll(|p, s| feed.message(slot, p, s.rx_ns)) {
                    Ok(true) => *h = now,
                    Ok(false) => break,
                    Err(e) => {
                        lost = Some(e.to_string());
                        break;
                    }
                }
            }
            if lost.is_none() && now - *h > SILENT_NS {
                lost = Some("silent".into());
            }
            if let (Some(why), Some(p)) = (lost, plans.get(slot)) {
                let sec = feed.now_s();
                writeln!(w, "# {sec} {} lost: {why}", p.name)?;
                eprintln!("{} lost: {why}", p.name);
                *conn = None;
                open(address.clone(), p.clone(), slot, to.clone());
            }
        }
        if now - ticked < 1_000_000_000 {
            continue;
        }
        ticked = now;
        let sec = feed.now_s();
        for (slot, (conn, last)) in conns.iter().zip(seen.iter_mut()).enumerate() {
            let Some(t) = conn.as_ref().and_then(|c| tcp_info(c.fd())) else {
                continue;
            };
            let since = Tcp {
                ooo: t.ooo.wrapping_sub(last.ooo),
                segs: t.segs.wrapping_sub(last.segs),
                rcv_space: t.rcv_space,
            };
            *last = t;
            // read just after the second it is of
            if sec > feed.written {
                if let Some(v) = feed.seconds.entry(sec - 1).or_default().tcp.get_mut(slot) {
                    *v = Some(since);
                }
            }
        }
        let until = sec - SETTLE_S;
        while let Some(first) = feed.seconds.first_entry() {
            if *first.key() >= until {
                break;
            }
            let (sec, second) = first.remove_entry();
            if sec >= feed.written {
                write_second(&mut w, sec, &second, &plans, &mut scratch)?;
            }
        }
        feed.written = feed.written.max(until);
        if now - minute.0 >= 60_000_000_000 {
            let cpu = process_cpu_ns();
            let share = 100.0 * (cpu - minute.1) as f64 / (now - minute.0) as f64;
            let line = format!(
                "# {sec} cpu {share:.1} % of a core, late past the second's row {}, unread {}",
                feed.after_written, feed.bad
            );
            writeln!(w, "{line}")?;
            eprintln!("{line}");
            minute = (now, cpu);
        }
        w.flush()?;
    }
    w.flush()?;
    Ok(())
}

fn ms_of(ns: i64) -> f64 {
    ns as f64 / 1e6
}

/// (class, statistic) of a row: the column of its count and of the value.
const STATS: [(&str, usize, usize); 8] = [
    ("ours p90", 18, 20),
    ("ours p99", 18, 21),
    ("all p90", 2, 5),
    ("all p99", 2, 6),
    ("btc p90", 8, 10),
    ("btc p99", 8, 11),
    ("quiet p90", 13, 15),
    ("quiet p99", 13, 16),
];
/// Sets a file may hold, in the order they are said in; WT and WB are of the first run's files.
const WHOS: [&str; 9] = ["ALL", "W1", "W2", "WT", "WB", "S4", "S8", "W1+W2", "S4+S8"];
/// The busiest seconds: so many of a hundred, by the prints of the full list.
const BUSIEST_OF_100: usize = 1;
/// A second is late when the line's statistic stands this much over its usual, ms.
const LATE_MS: f64 = 10.0;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let i = v.len().div_ceil(2).saturating_sub(1);
    v.get(i).copied().unwrap_or(f64::NAN)
}

fn pct_f(v: &mut [f64], pct: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    let i = (v.len() * pct).div_ceil(100).saturating_sub(1);
    v.get(i).copied().unwrap_or(f64::NAN)
}

type Secs = BTreeMap<i64, HashMap<String, Vec<String>>>;

fn field(m: &HashMap<String, Vec<String>>, who: &str, at: usize) -> Option<f64> {
    m.get(who)?.get(at)?.parse::<f64>().ok()
}

/// The burst seconds (the full list's p99 [`LATE_MS`] or more over its usual p50) on the full list and on a line without the
/// contracts our rules never trade, in one line: the medians over those seconds of the lateness itself, then of the same prints
/// (ours) on both. The full list is ALL (in the first run's files W1, and the line without them WT).
fn without_the_never_traded(secs: &Secs, whos: &[&str]) -> String {
    let (full, less) = if whos.contains(&"ALL") {
        ("ALL", "W1")
    } else {
        ("W1", "WT")
    };
    let usual = median(secs.values().filter_map(|m| field(m, full, 4)).collect());
    let burst: Vec<_> = secs
        .values()
        .filter(|m| field(m, full, 6).is_some_and(|p99| p99 - usual >= LATE_MS))
        .collect();
    let of = |w: &str, at: usize| median(burst.iter().filter_map(|m| field(m, w, at)).collect());
    format!(
        "Burst seconds ({full}'s p99 {LATE_MS} ms or more over its usual): {}. Lateness p50 / p99, ms: the full list ({full}) \
{:.2} / {:.2}, without the never-traded ({less}) {:.2} / {:.2}; our coins alone, on {full} {:.2} / {:.2}, on {less} {:.2} / {:.2}.",
        burst.len(),
        of(full, 4),
        of(full, 6),
        of(less, 4),
        of(less, 6),
        of(full, 19),
        of(full, 21),
        of(less, 19),
        of(less, 21),
    )
}

/// What every set had in the seconds with the most prints of the full list.
fn busiest_seconds(secs: &Secs, whos: &[&str], out: &mut impl Write) -> io::Result<()> {
    let full = if whos.contains(&"ALL") { "ALL" } else { "W1" };
    let mut by_prints: Vec<_> = secs.values().collect();
    by_prints.sort_by(|a, b| {
        let n = |m| field(m, full, 2).unwrap_or(0.0);
        n(b).total_cmp(&n(a))
    });
    by_prints.truncate((secs.len() * BUSIEST_OF_100).div_ceil(100));
    let fewest = by_prints.last().and_then(|m| field(m, full, 2));
    writeln!(
        out,
        "\nThe busiest seconds ({BUSIEST_OF_100} of 100 by {full}'s prints): {}, {} prints or more each.",
        by_prints.len(),
        fewest.unwrap_or(0.0)
    )?;
    writeln!(
        out,
        "| who | prints a second (median) | p50, ms | p99, ms | worst print, ms | usual p50, ms |"
    )?;
    writeln!(out, "|---|---|---|---|---|---|")?;
    for &w in whos {
        let of = |at: usize| by_prints.iter().filter_map(|m| field(m, w, at)).collect();
        let usual = secs.values().filter_map(|m| field(m, w, 4)).collect();
        writeln!(
            out,
            "| {w} | {:.0} | {:.2} | {:.2} | {:.2} | {:.2} |",
            median(of(2)),
            median(of(4)),
            median(of(6)),
            pct_f(&mut of(7), 100),
            median(usual),
        )?;
    }
    Ok(())
}

/// The seconds in which the line `by` was late, and what each of [`WHOS`] had in the same seconds. A line's usual is the median
/// over all seconds of its own p50 of the class, so that a longer road of one address is not counted as lateness.
fn read(input: impl BufRead, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    // sec -> who -> the row's fields
    let mut secs = Secs::new();
    for line in input.lines() {
        let line = line?;
        if line.starts_with('#') || line.starts_with("sec,") {
            continue;
        }
        let f: Vec<String> = line.split(',').map(String::from).collect();
        let (Some(sec), Some(who)) = (f.first().and_then(|s| s.parse().ok()), f.get(1)) else {
            continue;
        };
        if WHOS.contains(&who.as_str()) {
            secs.entry(sec).or_default().insert(who.clone(), f);
        }
    }
    let whos: Vec<&str> = WHOS
        .into_iter()
        .filter(|w| secs.values().any(|m| m.contains_key(*w)))
        .collect();
    // only seconds in which all have prints: a line away is no comparison
    secs.retain(|_, m| {
        whos.iter()
            .all(|w| m.get(*w).and_then(|f| f.get(2)).is_some_and(|n| n != "0"))
    });
    writeln!(out, "Seconds with every set heard: {}.", secs.len())?;
    let num = |f: &[String], at: usize| f.get(at).and_then(|v| v.parse::<f64>().ok());
    writeln!(out, "{}", without_the_never_traded(&secs, &whos))?;
    busiest_seconds(&secs, &whos, out)?;
    for (stat, n_at, at) in STATS {
        // p50 stands two columns before p90 and three before p99
        let p50_at = at - if stat.ends_with("p90") { 1 } else { 2 };
        let usual: HashMap<&str, f64> = whos
            .iter()
            .map(|&w| {
                let v = secs.values().filter_map(|m| num(m.get(w)?, p50_at));
                (w, median(v.collect()))
            })
            .collect();
        let excess = |m: &HashMap<String, Vec<String>>, w: &str| {
            let f = m.get(w)?;
            if num(f, n_at) == Some(0.0) {
                return None;
            }
            Some(num(f, at)? - usual.get(w)?)
        };
        for by in ["W1", "W2"] {
            let bad: Vec<&HashMap<String, Vec<String>>> = secs
                .values()
                .filter(|m| excess(m, by).is_some_and(|x| x >= LATE_MS))
                .collect();
            writeln!(
                out,
                "\n{stat}: seconds in which {by} is {LATE_MS} ms or more over its usual: {}",
                bad.len()
            )?;
            if bad.is_empty() {
                continue;
            }
            writeln!(
                out,
                "| who | seconds | usual p50, ms | median over usual, ms | 90 of 100 over usual, ms | still {LATE_MS} ms over | half of {by}'s or less |"
            )?;
            writeln!(out, "|---|---|---|---|---|---|---|")?;
            for &w in &whos {
                let pairs: Vec<(f64, f64)> = bad
                    .iter()
                    .filter_map(|m| Some((excess(m, w)?, excess(m, by)?)))
                    .collect();
                let mut x: Vec<f64> = pairs.iter().map(|p| p.0).collect();
                let still = pairs.iter().filter(|p| p.0 >= LATE_MS).count();
                let half = pairs.iter().filter(|p| p.0 <= p.1 / 2.0).count();
                writeln!(
                    out,
                    "| {w} | {} | {:.2} | {:.2} | {:.2} | {still} | {half} |",
                    x.len(),
                    usual.get(w).copied().unwrap_or(f64::NAN),
                    pct_f(&mut x, 50),
                    pct_f(&mut x, 90),
                )?;
            }
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.get(at + 1)
    };
    match args.first().map(String::as_str) {
        Some("run") => {
            let out = after("--out").ok_or("run: --out FILE")?;
            let minutes = after("--minutes").map_or(Ok(0), |m| m.parse())?;
            run(out, minutes)
        }
        Some("read") => {
            let file = std::fs::File::open(args.get(1).ok_or("read: FILE")?)?;
            read(io::BufReader::new(file), &mut io::stdout().lock())
        }
        _ => Err("lines-probe run --out FILE [--minutes M] | read FILE".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_busy_coins_stand_apart() {
        let coins: Vec<(String, u64)> =
            [("BTC", 100), ("ETH", 90), ("SOL", 80), ("A", 5), ("B", 4)]
                .map(|(n, t)| (n.to_string(), t))
                .to_vec();
        let lines = deal(&coins, 3);
        // both small ones to the lightest line: 80, then 85, against 90
        assert_eq!(lines, [vec!["BTC"], vec!["ETH"], vec!["SOL", "A", "B"]]);
        assert_eq!(deal(&coins, 1)[0].len(), 5);
        let coins: Vec<(String, u64)> = ["BTCUSDT", "BTCUSDC", "AUSDT"]
            .map(|n| (n.to_string(), 1))
            .to_vec();
        let traded = ["BTCUSDC", "AUSDT"].map(String::from).into();
        let w1 = groups("W1", 1, &coins, &traded);
        assert_eq!(w1, [vec!["BTCUSDC", "AUSDT"]]);
        assert_eq!(groups("ALL", 1, &coins, &traded)[0].len(), 3);
    }

    #[test]
    fn two_copies_give_each_print_its_first_arrival() {
        let s = |key, late_us| Sample {
            key,
            late_us,
            pre_ms: 1,
            len: 10,
            flags: 0,
        };
        let mut both = vec![s(2, 900), s(1, 500), s(2, 300), s(3, 100), s(1, 700)];
        first_of(&mut both);
        let r = row(&both, &mut Vec::new());
        assert_eq!((r.n, r.bytes), (3, 30));
        assert_eq!(r.classes[0], (3, [300, 500, 500, 500]));
        assert_eq!(r.classes[1].0, 0);
    }

    #[test]
    fn the_exchange_s_event_time_is_read() {
        assert_eq!(
            event_ms(br#"{"data":{"e":"trade","E":1234,"T":1230}}"#),
            Some(1234)
        );
        assert_eq!(event_ms(br#"{"result":null,"id":1}"#), None);
    }

    /// Rows as `run` writes them go back through `read`: in one second the full list is late, W1 less, S4 not.
    #[test]
    fn a_late_second_is_counted() {
        let sample = |key, late_us| Sample {
            key,
            late_us,
            pre_ms: 2,
            len: 100,
            flags: OURS,
        };
        let mut csv = Vec::new();
        writeln!(csv, "{HEAD}").unwrap();
        for sec in 0..5 {
            for (who, in_it) in [
                ("ALL", 60_000),
                ("W1", 30_000),
                ("W2", 2_000),
                ("S4", 2_000),
            ] {
                let late = if sec == 3 { in_it } else { 2_000 };
                let mut samples = vec![sample(1, late), sample(2, late)];
                if sec == 3 {
                    samples.push(sample(3, late));
                }
                let r = row(&samples, &mut Vec::new());
                write_row(&mut csv, sec, who, &r, None).unwrap();
            }
        }
        let text = String::from_utf8(csv.clone()).unwrap();
        let fields: Vec<usize> = text.lines().map(|l| l.split(',').count()).collect();
        assert!(fields.iter().all(|&n| n == fields[0]), "{text}");
        let mut out = Vec::new();
        read(&csv[..], &mut out).unwrap();
        let out = String::from_utf8(out).unwrap();
        for line in [
            "Seconds with every set heard: 5.",
            "the full list (ALL) 60.00 / 60.00, without the never-traded (W1) 30.00 / 30.00",
            "| ALL | 3 | 60.00 | 60.00 | 60.00 | 2.00 |",
            "| S4 | 3 | 2.00 | 2.00 | 2.00 | 2.00 |",
            "ours p99: seconds in which W1 is 10 ms or more over its usual: 1",
            "| S4 | 1 | 2.00 | 0.00 | 0.00 | 0 | 1 |",
        ] {
            assert!(out.contains(line), "{line}\n{out}");
        }
    }
}
