//! `alpha-bot-live run --dir DIR [--conns 2] [--spin] [--cpu N] [--minutes M]` starts in one of two modes, never switched while it
//! runs. Dry (the default): the core on the live prints, its acts at the simulator; no key, no order; `[--coins N] [--late-ms N]
//! [--feed-only] [--settings FILE]`. Live: `--live --settings FILE --key FILE`, the acts to the exchange by `bot/hands`;
//! `kb/task/TK-1129/join.md`. `warm --dir DIR` only fetches the past the core needs; `marketlot` names the contracts whose largest
//! market order is under 500 $; `joincheck SYMBOL YYYY-MM-DD` lays the join of raw prints beside the exchange's aggregates.

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::Bot;
use alpha_bot::types::E8;
use alpha_bot_hands::pulse::Socket;
use alpha_bot_hands::real::{Hosts, Maker};
use alpha_bot_hands::{keys, state, Hands};
use alpha_bot_live::address::Address;
use alpha_bot_live::clock::{now_ns, process_cpu_ns};
use alpha_bot_live::core::{Dry, LiveCore, NoCore};
use alpha_bot_live::disk::Disk;
use alpha_bot_live::engine::{Cmd, Engine, Rec, Shared};
use alpha_bot_live::http::Client;
use alpha_bot_live::join::Join;
use alpha_bot_live::live::{Live, OnDisk};
use alpha_bot_live::parse::{fixed, Symbols};
use alpha_bot_live::preflight::{self, SELL_FLAG};
use alpha_bot_live::ring::{ring, Producer};
use alpha_bot_live::risk;
use alpha_bot_live::settings::{Settings, REAL_FLAG};
use alpha_bot_live::slow::{list, offset, small_market_lot, Contract, Slow};
use alpha_bot_live::warm::Warm;
use alpha_bot_wire::{Coins, Writer};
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

    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|a| a == name)
    }

    fn number<T: std::str::FromStr>(&self, name: &str) -> Result<Option<T>, Box<dyn Error>> {
        self.value(name)
            .map(|v| v.parse().map_err(|_| format!("{name} {v}").into()))
            .transpose()
    }
}

/// How the feed and the threads are set, in either mode.
struct Options {
    dir: PathBuf,
    conns: usize,
    spin: bool,
    cpu: Option<usize>,
    minutes: Option<u64>,
}

fn options(a: &Args) -> Result<Options, Box<dyn Error>> {
    let dir = PathBuf::from(a.value("--dir").ok_or("--dir")?);
    let conns: usize = a.number("--conns")?.unwrap_or(2);
    if !(1..=8).contains(&conns) {
        return Err("--conns 1..8".into());
    }
    Ok(Options {
        dir,
        conns,
        spin: a.has("--spin"),
        cpu: a.number("--cpu")?,
        minutes: a.number("--minutes")?,
    })
}

/// The mode is chosen here, once: what follows never changes it.
fn run(a: &Args) -> Result<(), Box<dyn Error>> {
    if a.has("--live") {
        live(a)
    } else {
        dry(a)
    }
}

fn settings_of(path: &str) -> Result<Settings, Box<dyn Error>> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(Settings::parse(&text)?)
}

fn dry(a: &Args) -> Result<(), Box<dyn Error>> {
    let o = options(a)?;
    if o.dir.join(state::NAME).exists() {
        return Err("this directory holds the state of a live run: a dry run has its own".into());
    }
    if a.has("--key") {
        return Err("--key is for --live: a dry run has no key".into());
    }
    // A settings file gives the dry run the sizes and the made exchange of a live one.
    let settings = a.value("--settings").map(settings_of).transpose()?;
    let address = match &settings {
        Some(s) => s.address(s.tls()?),
        None => Address::binance()?,
    };
    let mut contracts = list(&address)?;
    if let Some(n) = a.number::<usize>("--coins")? {
        contracts.truncate(n);
    }
    if a.has("--feed-only") {
        return drive(&o, address, contracts, |_| Ok(NoCore), false);
    }
    // Off unless asked for: a host far from the exchange sends nothing under it.
    let late_ms = a.number("--late-ms")?;
    let risk = risk::load(&o.dir)?;
    let size = settings.map_or_else(Default::default, |s| s.size());
    let core = |coins| Ok(Dry::sized(coins, risk, late_ms, size));
    drive(&o, address, contracts, core, true)
}

fn live(a: &Args) -> Result<(), Box<dyn Error>> {
    // Everything that can be refused without a connection is refused first.
    let o = options(a)?;
    let settings = settings_of(
        a.value("--settings")
            .ok_or("--live needs --settings <file>")?,
    )?;
    let key = PathBuf::from(a.value("--key").ok_or("--live needs --key <file>")?);
    if settings.real() && !a.has(REAL_FLAG) {
        return Err(format!(
            "the settings name an address that is not this machine's: refused without {REAL_FLAG}"
        )
        .into());
    }
    if a.has("--feed-only") || a.has("--coins") || a.has("--late-ms") {
        return Err("--feed-only, --coins and --late-ms are the dry run's".into());
    }
    if o.dir.join(risk::NAME).exists() {
        return Err(format!(
            "{} is the paper count of a dry run: live keeps a directory of its own",
            o.dir.join(risk::NAME).display()
        )
        .into());
    }
    let account = keys::load(&key)?;
    let api_key = account.api_key().to_vec();
    std::fs::create_dir_all(&o.dir)?;

    let tls = settings.tls()?;
    let address = settings.address(tls.clone());
    let contracts = list(&address)?;
    let rows: Vec<(&str, _, _)> = contracts
        .iter()
        .map(|c| (c.name.as_str(), c.tick, c.lot))
        .collect();
    let coins = Coins::listed(&rows);
    let mut saved = state::load(&o.dir, &coins)?;
    let now_ms = u64::try_from((now_ns() + offset(&address)?.0) / 1_000_000)?;
    let start = now_ms / 1_000;
    let writer = Writer::new(start, keys::load(&key)?);
    let (hedge, held) = preflight::account(&address, &writer, &api_key, &coins, now_ms)?;
    if preflight::judge(hedge, &held, &mut saved, a.has(SELL_FLAG))? > 0 {
        if let Some(s) = &saved {
            state::save(&o.dir, s, &coins)?;
        }
    }
    let pulse = Socket::open(&o.dir.join("bot.sock"), &settings.guard).map_err(|e| {
        format!(
            "the safety program at {} is not there: {e}",
            settings.guard.display()
        )
    })?;
    let hosts = Hosts {
        api: settings.api.clone(),
        stream: settings.stream.clone(),
        rest: settings.rest.clone(),
        tls,
    };
    let maker = Maker::start(hosts, &api_key)?;
    let hands = Hands::new(start, account, coins.clone(), maker, pulse, saved);
    let keep = OnDisk::new(o.dir.clone(), coins)?;
    let core = |room: usize| {
        let set = alpha_bot::main_loop::Settings {
            size: settings.size(),
            ..Default::default()
        };
        let bot = Bot::new(set, &vec![Rules::default(); room]);
        Ok(Live::new(room, bot, hands, saved, keep))
    };
    drive(&o, address, contracts, core, true)
}

/// The threads of a run around `core`: the feed, the log, the past of the coins.
fn drive<C: LiveCore + Send + 'static>(
    o: &Options,
    address: Address,
    contracts: Vec<Contract>,
    core: impl FnOnce(usize) -> Result<C, Box<dyn Error>>,
    warmed: bool,
) -> Result<(), Box<dyn Error>> {
    let (dir, conns, spin, cpu, minutes) = (&o.dir, o.conns, o.spin, o.cpu, o.minutes);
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
    shared
        .offset_ns
        .store(offset(&address)?.0, Ordering::Relaxed);
    let (producer, consumer) = ring::<Rec>(RING);
    let (cmd_tx, cmd_rx) = sync_channel(64);
    let (name_tx, name_rx) = channel();
    let engine_done = Arc::new(AtomicBool::new(false));
    let disk = Disk::new(dir, names.clone(), name_rx, shared.clone())?;
    let done = engine_done.clone();
    let guard = StopOnExit(shared.clone());
    let disk = std::thread::Builder::new()
        .name("bot-disk".into())
        .spawn(move || {
            let _guard = guard;
            disk.run(consumer, &done)
        })?;
    let core = core(names.len() + SPARE)?;
    let engine = first_thread(sym, core, producer, &shared, cmd_rx, (conns, spin, cpu))?;
    let (started, cpu_at_start) = (now_ns(), process_cpu_ns());

    if warmed {
        let warm = Warm {
            address: address.clone(),
            contracts,
            dir: dir.clone(),
            shared: shared.clone(),
            cmds: cmd_tx.clone(),
        };
        std::thread::Builder::new()
            .name("bot-warm".into())
            .spawn(move || {
                // The start comes first: what is held is laid beside the account before the past is asked for.
                while !warm.shared.settled.load(Ordering::Relaxed) {
                    if warm.shared.stop.load(Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                warm.run()
            })?;
    }
    let slow = Slow {
        address,
        names: names.clone(),
        conns,
        shared: shared.clone(),
        cmds: cmd_tx,
        disk_names: name_tx,
    };
    let stopper = shared.clone();
    let until = minutes.map(|m| Instant::now() + Duration::from_secs(60 * m));
    std::thread::spawn(move || loop {
        if SIGNALLED.load(Ordering::Relaxed) || until.is_some_and(|u| Instant::now() >= u) {
            stopper.closing.store(true, Ordering::Relaxed);
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    });
    // Until the first thread has closed down, or a thread has died.
    slow.run(None);

    shared.stop.store(true, Ordering::Relaxed);
    engine.join().map_err(|_| "the first thread died")??;
    engine_done.store(true, Ordering::Release);
    let t = disk.join().map_err(|_| "the disk thread died")??;
    // With no end time only a signal ends a run; anything else is a failure, for systemd to start it again.
    if !shared.closing.load(Ordering::Relaxed) {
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
    let address = Address::binance()?;
    let shared = Arc::new(Shared::default());
    shared
        .offset_ns
        .store(offset(&address)?.0, Ordering::Relaxed);
    let (cmds, rx) = sync_channel(64);
    let mut contracts = list(&address)?;
    if let Some(n) = a.number::<usize>("--coins")? {
        contracts.truncate(n);
    }
    let warm = Warm {
        address,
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
) -> std::io::Result<std::thread::JoinHandle<std::io::Result<()>>> {
    // The core's memory is asked for here, before the start; the thread owns it to the end.
    let engine = Engine::new(sym, core, ring, shared.clone(), cmds, conns, spin);
    let guard = StopOnExit(shared.clone());
    std::thread::Builder::new()
        .name("bot-engine".into())
        .spawn(move || {
            let _guard = guard;
            engine.run(cpu).finish()
        })
}

fn market_lot() -> Result<(), Box<dyn Error>> {
    let (all, small) = small_market_lot(&Address::binance()?, 500 * E8)?;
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
    let mut c = Address::binance()?.archive()?;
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
