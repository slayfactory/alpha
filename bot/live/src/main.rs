//! `alpha-bot-live run --dir DIR [--conns 2] [--spin] [--cpu N] [--minutes M] [--coins N] [--late-ms N] [--feed-only]` — the dry run: the
//! core on the live prints with its orders at the simulator; with `--feed-only` the feed, the counts and the log alone. No key,
//! no order. `marketlot` — contracts whose largest market order is under 500 $. `warm --dir DIR` — only fetches the past the core needs and says how far it got.
//! `alpha-bot-live joincheck SYMBOL YYYY-MM-DD` — the join of raw prints beside the exchange's aggregate
//! ones on a day of the public archive.

use alpha_bot::types::E8;
use alpha_bot_live::clock::{now_ns, process_cpu_ns};
use alpha_bot_live::core::{Dry, LiveCore, NoCore};
use alpha_bot_live::disk::Disk;
use alpha_bot_live::engine::{Cmd, Engine, Rec, Shared};
use alpha_bot_live::http::{tls_config, Client, ARCHIVE};
use alpha_bot_live::join::Join;
use alpha_bot_live::parse::{fixed, Symbols};
use alpha_bot_live::ring::{ring, Producer};
use alpha_bot_live::risk;
use alpha_bot_live::slow::{list, offset, small_market_lot, Slow};
use alpha_bot_live::warm::Warm;
use std::collections::HashSet;
use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Places of the core's table over the coins listed at the start.
const SPARE: usize = 64;
/// Records the ring holds: some seconds of the busiest hour.
const RING: usize = 1 << 18;

static SIGNALLED: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    SIGNALLED.store(true, Ordering::Relaxed);
}

struct Args(Vec<String>);

impl Args {
    fn value(&self, name: &str) -> Option<&str> {
        let at = self.0.iter().position(|a| a == name)?;
        self.0.get(at + 1).map(String::as_str)
    }

    fn number<T: std::str::FromStr>(&self, name: &str) -> Result<Option<T>, Box<dyn Error>> {
        self.value(name)
            .map(|v| v.parse().map_err(|_| format!("{name} {v}").into()))
            .transpose()
    }
}

fn run(a: &Args) -> Result<(), Box<dyn Error>> {
    let dir = PathBuf::from(a.value("--dir").ok_or("--dir")?);
    let conns: usize = a.number("--conns")?.unwrap_or(2);
    if !(1..=8).contains(&conns) {
        return Err("--conns 1..8".into());
    }
    let spin = a.0.iter().any(|x| x == "--spin");
    let cpu: Option<usize> = a.number("--cpu")?;
    let minutes: Option<u64> = a.number("--minutes")?;
    let config = tls_config()?;
    let mut contracts = list(&config)?;
    if let Some(n) = a.number::<usize>("--coins")? {
        contracts.truncate(n);
    }
    let names: Vec<String> = contracts.iter().map(|c| c.name.clone()).collect();
    let mut sym = Symbols::default();
    for n in &names {
        sym.insert(n.as_bytes()).ok_or("the coin table is full")?;
    }
    eprintln!("{} coins, {conns} connections, spin {spin}", names.len());

    // SAFETY: the handler only stores to an atomic.
    unsafe {
        let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        libc::signal(libc::SIGTERM, handler);
        libc::signal(libc::SIGINT, handler);
    }
    let shared = Arc::new(Shared::default());
    let (producer, consumer) = ring::<Rec>(RING);
    let (cmd_tx, cmd_rx) = sync_channel(64);
    let (name_tx, name_rx) = channel();
    let engine_done = Arc::new(AtomicBool::new(false));
    let disk = Disk::new(&dir, names.clone(), name_rx, shared.clone())?;
    let done = engine_done.clone();
    let guard = StopOnExit(shared.clone());
    let disk = std::thread::Builder::new()
        .name("bot-disk".into())
        .spawn(move || {
            let _guard = guard;
            disk.run(consumer, &done)
        })?;
    let feed_only = a.0.iter().any(|x| x == "--feed-only");
    let engine = if feed_only {
        first_thread(sym, NoCore, producer, &shared, cmd_rx, (conns, spin, cpu))?
    } else {
        // Off unless asked for: a host far from the exchange sends nothing under it.
        let late_ms = a.number("--late-ms")?;
        let core = Dry::new(names.len() + SPARE, risk::load(&dir)?, late_ms);
        first_thread(sym, core, producer, &shared, cmd_rx, (conns, spin, cpu))?
    };
    let (started, cpu_at_start) = (now_ns(), process_cpu_ns());

    if !feed_only {
        shared
            .offset_ns
            .store(offset(&config)?.0, Ordering::Relaxed);
        let warm = Warm {
            config: config.clone(),
            contracts,
            dir: dir.clone(),
            shared: shared.clone(),
            cmds: cmd_tx.clone(),
        };
        std::thread::Builder::new()
            .name("bot-warm".into())
            .spawn(move || warm.run())?;
    }
    let slow = Slow {
        config,
        names: names.clone(),
        conns,
        shared: shared.clone(),
        cmds: cmd_tx,
        disk_names: name_tx,
    };
    let stopper = shared.clone();
    std::thread::spawn(move || loop {
        if SIGNALLED.load(Ordering::Relaxed) {
            stopper.stop.store(true, Ordering::Relaxed);
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    });
    slow.run(minutes.map(|m| Instant::now() + Duration::from_secs(60 * m)));

    shared.stop.store(true, Ordering::Relaxed);
    engine.join().map_err(|_| "the first thread died")?;
    engine_done.store(true, Ordering::Release);
    let t = disk.join().map_err(|_| "the disk thread died")??;
    // With no end time only a signal ends a run; anything else is a failure, for systemd to start it again.
    if minutes.is_none() && !SIGNALLED.load(Ordering::Relaxed) {
        return Err("the run stopped by itself".into());
    }
    let wall = (now_ns() - started) as f64;
    let count = |x: &std::sync::atomic::AtomicU64| x.load(Ordering::Relaxed);
    println!("seconds {:.0}, coins {}", wall / 1e9, names.len());
    println!(
        "prints {}, again {}, missing ids {} (filled late {}, lost coin-holes {}), withheld {}, unknown {}, bad {}, ring lost {}",
        t.prints,
        count(&shared.again),
        t.missing.saturating_sub(t.filled_late),
        t.filled_late,
        t.holes,
        count(&shared.withheld),
        count(&shared.unknown),
        count(&shared.bad),
        count(&shared.ring_lost),
    );
    println!(
        "news delay ms 50/90/99: {:.1} / {:.1} / {:.1}; longest inside the first thread {} us",
        t.delay_ms[0], t.delay_ms[1], t.delay_ms[2], t.max_inside_us
    );
    println!(
        "cpu share of one core: first thread {:.3}, whole process {:.3}; connections lost {}; {} bytes written ({:.1} MB a day at this rate, without sends)",
        shared.engine_cpu_ns.load(Ordering::Relaxed) as f64 / wall,
        (process_cpu_ns() - cpu_at_start) as f64 / wall,
        t.lost_links,
        t.bytes,
        t.bytes as f64 / 1e6 * 86_400e9 / wall,
    );
    Ok(())
}

fn warm(a: &Args) -> Result<(), Box<dyn Error>> {
    let dir = PathBuf::from(a.value("--dir").ok_or("--dir")?);
    std::fs::create_dir_all(&dir)?;
    let config = tls_config()?;
    let shared = Arc::new(Shared::default());
    shared
        .offset_ns
        .store(offset(&config)?.0, Ordering::Relaxed);
    let (cmds, rx) = sync_channel(64);
    let mut contracts = list(&config)?;
    if let Some(n) = a.number::<usize>("--coins")? {
        contracts.truncate(n);
    }
    let warm = Warm {
        config,
        contracts,
        dir,
        shared,
        cmds,
    };
    let started = Instant::now();
    let core = std::thread::spawn(move || rx.iter().count());
    let got = warm.all()?;
    drop(warm);
    let told = core.join().map_err(|_| "the reader died")?;
    println!(
        "warm-up in {:.0} s: {got:?}, {told} messages to the core",
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Stops the run when a thread of it ends, by a panic too: the process must not live on without it.
struct StopOnExit(Arc<Shared>);

impl Drop for StopOnExit {
    fn drop(&mut self) {
        self.0.stop.store(true, Ordering::Relaxed);
    }
}

fn first_thread<C: LiveCore + Send + 'static>(
    sym: Symbols,
    core: C,
    ring: Producer<Rec>,
    shared: &Arc<Shared>,
    cmds: Receiver<Cmd>,
    (conns, spin, cpu): (usize, bool, Option<usize>),
) -> std::io::Result<std::thread::JoinHandle<()>> {
    // The core's memory is asked for here, before the start; the thread owns it to the end.
    let engine = Engine::new(sym, core, ring, shared.clone(), cmds, conns, spin);
    let guard = StopOnExit(shared.clone());
    std::thread::Builder::new()
        .name("bot-engine".into())
        .spawn(move || {
            let _guard = guard;
            drop(engine.run(cpu));
        })
}

fn market_lot() -> Result<(), Box<dyn Error>> {
    let (all, small) = small_market_lot(&tls_config()?, 500 * E8)?;
    println!(
        "{} of {all} contracts cannot carry 500 $ in one market order at the last price:",
        small.len()
    );
    for (name, usd) in small {
        println!("{name}\t{:.0} $", usd as f64 / E8 as f64);
    }
    Ok(())
}

/// The one file of a day's zip as text.
fn archive(c: &mut Client, kind: &str, symbol: &str, date: &str) -> Result<String, Box<dyn Error>> {
    let path = format!("/data/futures/um/daily/{kind}/{symbol}/{symbol}-{kind}-{date}.zip");
    let csv = alpha_bot_live::zip::first_file(&c.ok(&path)?)?;
    Ok(String::from_utf8(csv)?)
}

fn joincheck(symbol: &str, date: &str) -> Result<(), Box<dyn Error>> {
    let mut c = Client::connect(ARCHIVE, tls_config()?)?;
    // agg_trade_id, price, quantity, first_trade_id, last_trade_id, transact_time, is_buyer_maker
    let theirs: HashSet<u64> = archive(&mut c, "aggTrades", symbol, date)?
        .lines()
        .filter_map(|l| l.split(',').nth(3)?.parse().ok())
        .collect();
    // id, price, qty, quote_qty, time, is_buyer_maker
    let mut join = Join::default();
    let (mut raw, mut ours, mut both) = (0u64, 0u64, 0u64);
    for l in archive(&mut c, "trades", symbol, date)?.lines() {
        let f: Vec<&str> = l.split(',').collect();
        let [id, px, _, _, time, maker] = f[..] else {
            continue;
        };
        let (Ok(id), Ok(time), Some(px)) = (id.parse(), time.parse(), fixed(px.as_bytes(), &mut 0))
        else {
            continue;
        };
        raw += 1;
        if join.starts(px, maker != "true", time, id) {
            ours += 1;
            both += u64::from(theirs.contains(&id));
        }
    }
    println!(
        "{symbol} {date}: raw {raw}, exchange's aggregate {}, joined here {ours}, starting on the same trade {both}",
        theirs.len()
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let a = Args(std::env::args().skip(1).collect());
    match a.0.first().map(String::as_str) {
        Some("run") => run(&a),
        Some("warm") => warm(&a),
        Some("marketlot") => market_lot(),
        Some("joincheck") => match (a.0.get(1), a.0.get(2)) {
            (Some(s), Some(d)) => joincheck(s, d),
            _ => Err("joincheck SYMBOL YYYY-MM-DD".into()),
        },
        _ => Err("run | warm | marketlot | joincheck".into()),
    }
}
