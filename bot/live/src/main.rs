//! `alpha-bot-live run --dir DIR [--conns 2] [--spin] [--cpu N] [--minutes M]` starts in one of two modes, never switched while it
//! runs. Dry (the default): the core on the live prints, its acts at the simulator; no key, no order; `[--coins N] [--late-ms N]
//! [--hold-ms N] [--no-old-step] [--feed-only] [--settings FILE]`. Live: `--live --settings FILE --key FILE [--no-old-step]`, the acts to the exchange by `bot/hands`;
//! `kb/task/TK-1129/join.md`. `prepare --settings FILE --key FILE` sets hedge mode, cross and 10x and sends no order;
//! `drill --settings FILE --key FILE --coin SYMBOL [--dir DIR] [--leave-a-lot] [--own-stop] [--stop-unfilled] [--spare-stop]` is the ladder's step
//! (a2), with the locks of live: `kb/task/TK-1129/first-day.md`; `probe` (the same flags) measures five mechanics of the exchange with
//! 20 $ orders: `kb/task/TK-1129/mechanics.md`. `warm --dir DIR` only fetches the past the core needs; `marketlot` names the contracts whose largest
//! market order is under 500 $; `joincheck SYMBOL YYYY-MM-DD` lays the join of raw prints beside the exchange's aggregates.

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::Bot;
use alpha_bot::types::{Coin, E8};
use alpha_bot_hands::pulse::{NoGuard, Socket};
use alpha_bot_hands::real::{Hosts, Maker};
use alpha_bot_hands::ACCEPT_FLAG;
use alpha_bot_hands::{keys, state, Hands};
use alpha_bot_live::address::Address;
use alpha_bot_live::away;
use alpha_bot_live::clock::{now_ns, process_cpu_ns, DAY_MS};
use alpha_bot_live::core::{Dry, LiveCore, NoCore, BAR_CLOSE_MS};
use alpha_bot_live::disk::{crowd_sent, dummies_sent, triggers_sent, Disk, Word};
use alpha_bot_live::drill::probe::Probe;
use alpha_bot_live::drill::{Clock, Drill, Plan, Real, Record, Tap, ENTRY_USD, MAX_OUT_USD};
use alpha_bot_live::engine::{Cmd, Engine, Rec, Shared};
use alpha_bot_live::groups::Groups;
use alpha_bot_live::http::Client;
use alpha_bot_live::join::Join;
use alpha_bot_live::line;
use alpha_bot_live::live::{Live, OnDisk};
use alpha_bot_live::parse::{fixed, Symbols};
use alpha_bot_live::pick::{self, Chooser};
use alpha_bot_live::pool::{Pool, Took};
use alpha_bot_live::preflight::{self, SELL_FLAG};
use alpha_bot_live::prepare::{Prepare, PACE_MS};
use alpha_bot_live::ring::{ring, Producer};
use alpha_bot_live::risk;
use alpha_bot_live::settings::{Lines, Settings, CLOCK_RTT_MS, REAL_FLAG};
use alpha_bot_live::slow::{
    day_trades, every, heard, list, offset, small_market_lot, Contract, Picking, Quiet, Slow,
};
use alpha_bot_live::warm::Warm;
use alpha_bot_wire::{Coins, Writer};
use std::collections::{BTreeSet, HashSet};
use std::error::Error;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Places of the core's table over the coins listed at the start.
const SPARE: usize = 64;
/// The dry run's delay line, when the command line does not say: a print waits this long.
const HOLD_MS: i64 = 2_000;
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
        return drive(
            &o,
            address,
            contracts,
            |_| Ok(NoCore),
            None,
            Line::Off,
            None,
            None,
            settings.map_or_else(Default::default, |s| (s.lines, s.lines_pick)),
        );
    }
    // Off unless asked for: a host far from the exchange sends nothing under it.
    let late_ms = a.number("--late-ms")?;
    let risk = risk::load(&o.dir)?;
    // the clock's gate is judged here as live would, and holds nothing back
    let rtt = Some((
        settings.as_ref().map_or(CLOCK_RTT_MS, |s| s.clock_rtt_ms),
        true,
    ));
    // nothing is held at a dry run's start
    let quiet = settings.as_ref().and_then(|s| s.quiet_list.clone());
    let quiet = quiet.map(|file| (file, BTreeSet::new()));
    let lines = settings
        .as_ref()
        .map_or_else(Default::default, |s| (s.lines, s.lines_pick));
    let size = settings.map_or_else(Default::default, |s| s.size());
    let core = |coins| Ok(Dry::sized(coins, risk, late_ms, size));
    let line = Line::Held(a.number("--hold-ms")?.unwrap_or(HOLD_MS));
    let old_step = !a.has("--no-old-step");
    drive(
        &o,
        address,
        contracts,
        core,
        Some(old_step),
        line,
        rtt,
        quiet,
        lines,
    )
}

/// What stands between a command line and an order: the settings file, the key file, and for an address that is not this machine's
/// the flag spelled in full.
fn locks(a: &Args, what: &str) -> Result<(Settings, PathBuf), Box<dyn Error>> {
    let settings = settings_of(
        a.value("--settings")
            .ok_or_else(|| format!("{what} needs --settings <file>"))?,
    )?;
    let key = a
        .value("--key")
        .ok_or_else(|| format!("{what} needs --key <file>"))?;
    if settings.real() && !a.has(REAL_FLAG) {
        return Err(format!(
            "the settings name an address that is not this machine's: refused without {REAL_FLAG}"
        )
        .into());
    }
    Ok((settings, PathBuf::from(key)))
}

/// Hedge mode, cross and 10x on every traded coin (16A.26); no order.
fn prepare(a: &Args) -> Result<(), Box<dyn Error>> {
    let (settings, key) = locks(a, "prepare")?;
    let account = keys::load(&key)?;
    let api_key = account.api_key().to_vec();
    let address = settings.address(settings.tls()?);
    let contracts = list(&address)?;
    let coins: Vec<&str> = contracts
        .iter()
        .filter(|c| c.crypto && c.trading)
        .map(|c| c.name.as_str())
        .collect();
    let writer = Writer::new(0, account);
    let skew = offset(&address)?.0;
    let mut around = Real::new(address, &api_key)?;
    let done = Prepare {
        around: &mut around,
        writer: &writer,
        now_ms: &|| u64::try_from((now_ns() + skew) / 1_000_000).unwrap_or(0),
        pace: &mut || std::thread::sleep(Duration::from_millis(PACE_MS)),
        say: &mut |line| println!("{line}"),
    }
    .run(&coins)?;
    println!(
        "prepare: {} coins, {} changed, {} already right, {} requests refused; no order was sent",
        coins.len(),
        done.changed,
        done.right,
        done.refused
    );
    Ok(())
}

/// The ladder's step (a2): `bot/live/src/drill.rs`, `kb/task/TK-1129/first-day.md`; or its `probe` mode (В-410): the same locks,
/// limits and safety program, `bot/live/src/drill/probe.rs`, `kb/task/TK-1129/mechanics.md`.
fn drill(a: &Args, what: &str) -> Result<(), Box<dyn Error>> {
    let probe = what == "probe";
    let (settings, key) = locks(a, what)?;
    let symbol = a.value("--coin").ok_or("--coin <SYMBOL> is needed")?;
    let dir = PathBuf::from(a.value("--dir").unwrap_or(what));
    let leave = a.has("--leave-a-lot") && !probe;
    let own_stop = match (a.has("--own-stop") && !probe, settings.own_stop) {
        (true, None) => {
            return Err("--own-stop wants own_stop market or limit in the settings".into())
        }
        (true, kind) => kind,
        (false, _) => None,
    };
    let exits = ["--stop-unfilled", "--spare-stop"].map(|f| a.has(f) && !probe);
    let entry = settings.order_usd.min(ENTRY_USD) * E8;
    let max_out = settings.max_out_usd.min(MAX_OUT_USD) * E8;
    if entry < 10 * E8 || max_out < 2 * entry {
        return Err("the drill wants order_usd from 10 and max_out_usd of two orders".into());
    }
    if leave && dir.join(state::NAME).exists() {
        return Err("--leave-a-lot wants a directory with no state file: the bot's start reads what it writes".into());
    }
    if dir.join(risk::NAME).exists() {
        return Err("this directory holds a dry run: give the drill its own".into());
    }
    let account = keys::load(&key)?;
    let api_key = account.api_key().to_vec();
    std::fs::create_dir_all(&dir)?;

    let tls = settings.tls()?;
    let address = settings.address(tls.clone());
    let contracts = list(&address)?;
    let rows: Vec<(&str, _, _)> = contracts
        .iter()
        .map(|c| (c.name.as_str(), c.tick, c.lot))
        .collect();
    let coins = Coins::listed(&rows);
    let coin = coins
        .find(symbol.as_bytes())
        .ok_or("--coin: no such contract among those traded")?;
    let contract = contracts
        .iter()
        .find(|c| c.name == symbol)
        .ok_or("--coin: no such contract")?;
    if !contract.crypto {
        return Err("--coin: only a crypto perpetual in USDT is traded".into());
    }
    let (offset_ns, rtt_ns) = offset(&address)?;
    let clock: Clock = Rc::new(move || now_ns() + offset_ns);
    let start = u64::try_from(clock() / 1_000_000_000)?;
    let path = dir.join(format!("{what}-{start}.log"));
    let record = Record::new(Some(std::fs::File::create(&path)?), clock.clone(), &api_key);
    let hosts = Hosts {
        api: settings.api.clone(),
        stream: settings.stream.clone(),
        rest: settings.rest.clone(),
        tls,
    };
    let maker = Maker::start(hosts, &api_key)?;
    let around = Real::new(address, &api_key)?;
    let signer = Writer::new(start, keys::load(&key)?);
    let plan = Plan {
        symbol: symbol.to_string(),
        coin,
        tick: contract.tick,
        step: contract.lot,
        entry,
        max_out,
        offset_ms: offset_ns / 1_000_000,
        clock_error: rtt_ns / 2,
        leave,
    };
    let lines = record.clone();
    let say = Box::new(move |line: &str| {
        println!("{line}");
        lines.borrow_mut().add("line", line.as_bytes());
    });
    let ran = if leave {
        // no pulse: the safety program would sell the lot within a second, and nobody would see the bot's start do it
        let maker = Tap::new(maker, record.clone());
        let hands = Hands::new(start, account, coins.clone(), maker, NoGuard, None);
        let mut drill = Drill::new(hands, around, signer, record, clock, plan, say);
        let ran = drill.run();
        if ran.is_ok() {
            state::save(&dir, &drill.left(start), &coins)?;
            println!(
                "now start the bot: alpha-bot-live run --live --spin --dir {} ...: its start must close the long",
                dir.display()
            );
        }
        ran
    } else {
        let pulse =
            Socket::open(&dir.join(format!("{what}.sock")), &settings.guard).map_err(|e| {
                format!(
                    "the safety program at {} is not there: {e}",
                    settings.guard.display()
                )
            })?;
        let ran = if probe {
            Probe::new(maker, pulse, around, signer, record, clock, plan, say).run()
        } else {
            let maker = Tap::new(maker, record.clone());
            let hands = Hands::new(start, account, coins, maker, pulse, None);
            let mut drill = Drill::new(hands, around, signer, record, clock, plan, say);
            if let Some(kind) = own_stop {
                drill.own_stop(kind);
            }
            drill.exit_paths(exits[0], exits[1]);
            drill.run()
        };
        println!(
            "start the safety program anew before the bot: its pulse has stopped, it has fired"
        );
        ran
    };
    println!(
        "(viii) every request and reply, keys left out: {}",
        path.display()
    );
    ran.map_err(Into::into)
}

fn live(a: &Args) -> Result<(), Box<dyn Error>> {
    // Everything that can be refused without a connection is refused first.
    let o = options(a)?;
    let (settings, key) = locks(a, "--live")?;
    let dry = ["--feed-only", "--coins", "--late-ms", "--hold-ms"];
    if dry.iter().any(|f| a.has(f)) {
        return Err(format!("{} are the dry run's", dry.join(", ")).into());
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
    preflight::own_dir(&o.dir, settings.deposit_usd)?;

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
    // above every earlier run's, even if the clock stepped back
    let start = state::next_run(saved.as_ref(), now_ms / 1_000);
    let writer = Writer::new(start, keys::load(&key)?);
    let (hedge, held) = preflight::account(&address, &writer, &api_key, &coins, now_ms)?;
    // what was sold while no bot listened, before the state is laid beside the account
    let (gone, unseen_ms) = match &saved {
        Some(s) => {
            let mut get = preflight::reader(&address, &api_key)?;
            let away = away::sold(&mut get, &writer, &coins, s, &held, now_ms)?;
            (away.gone, away.unseen_ms)
        }
        None => (Vec::new(), None),
    };
    if let Some(s) = saved.as_mut().filter(|_| !gone.is_empty()) {
        let size = settings.size();
        for g in &gone {
            println!(
                "sold while no bot listened: coin {} {:?} by {}, $ {:.2}",
                g.coin.0,
                g.side,
                g.by,
                g.usd as f64 / 1e8
            );
            s.risk.beside(&size, g.usd);
            // counted once: the next start reads from here
            s.mark_ms = s.mark_ms.max(g.ms);
        }
        if let Some(at) = unseen_ms {
            eprintln!(
                "ALARM: a trade at {at} ms is of no lot the state knows: its result is in no brake; the start stops at it unless \
                 {ACCEPT_FLAG}"
            );
            if !a.has(ACCEPT_FLAG) {
                s.mark_ms = s.mark_ms.min(at - 1);
            }
        }
        state::save(&o.dir, s, &coins)?;
    }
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
    let mut hands = Hands::new(start, account, coins.clone(), maker, pulse, saved);
    if settings.dummies > 0 {
        let day = i64::try_from(now_ms)? / DAY_MS;
        hands.dummies(settings.dummies, dummies_sent(&o.dir, day));
    }
    if settings.crowd_dummies > 0 {
        let day = i64::try_from(now_ms)? / DAY_MS;
        let earlier: Vec<_> = crowd_sent(&o.dir, day)
            .into_iter()
            .map(|(name, n, filled)| (coins.find(name.as_bytes()), n, filled))
            .collect();
        hands.crowd_dummies(settings.crowd_dummies, &earlier);
    }
    hands.own_stop(settings.own_stop);
    if settings.trigger_dummies > 0 {
        let day = i64::try_from(now_ms)? / DAY_MS;
        hands.trigger_dummies(settings.trigger_dummies, triggers_sent(&o.dir, day));
    }
    if a.has(ACCEPT_FLAG) {
        // trades on the account that the state file has not seen are taken by a man's word
        hands.accept_newer_trades();
    }
    // the shares' margin mode is not ours to alarm at
    for (i, _) in contracts.iter().enumerate().filter(|(_, c)| !c.crypto) {
        hands.foreign(Coin(u16::try_from(i)?));
    }
    // a coin the state holds something of is heard until the first thread says it holds nothing
    let held: BTreeSet<u16> = hands
        .ledger()
        .open()
        .map(|r| r.coin.0)
        .chain(hands.ledger().holdings().map(|h| h.coin.0))
        .collect();
    let quiet = settings.quiet_list.clone().map(|file| (file, held));
    let keep = OnDisk::new(o.dir.clone(), coins)?;
    let listed = contracts.len();
    let core = |room: usize| {
        let set = alpha_bot::main_loop::Settings {
            size: settings.size(),
            // 11.4: a bar closes on its time, the last prints of the road let in
            bar_close_ms: BAR_CLOSE_MS,
            own_stop: settings.own_stop,
            ..Default::default()
        };
        let bot = Bot::new(set, &vec![Rules::default(); room]);
        let mut live = Live::new(room, listed, bot, hands, saved, keep);
        live.sold_before(&gone);
        Ok(live)
    };
    let rtt = Some((settings.clock_rtt_ms, false));
    drive(
        &o,
        address,
        contracts,
        core,
        Some(!a.has("--no-old-step")),
        Line::Off,
        rtt,
        quiet,
        (settings.lines, settings.lines_pick),
    )
}

/// The dry run's delay line, or none: live, a gap stops the coin's sends instead.
enum Line {
    Off,
    /// How long a print waits, ms.
    Held(i64),
}

/// What the first thread is given beside the core: the dry run's delay line, the coins the full line hears and the core does not
/// (`lines full+ours`), each coin's group (`lines split N`).
struct Feed {
    line: Line,
    off: Option<Vec<u16>>,
    groups: Option<Vec<(u16, u8)>>,
    /// `lines_pick`.
    tap: Option<pick::Tap>,
}

/// The threads of a run around `core`: the feed, the log, the past of the coins. `past` = none for the feed alone, else
/// whether the step of the day before yesterday may stand.
#[allow(
    clippy::too_many_arguments,
    reason = "the run's parts, each asked once"
)]
fn drive<C: LiveCore + Send + 'static>(
    o: &Options,
    address: Address,
    mut contracts: Vec<Contract>,
    core: impl FnOnce(usize) -> Result<C, Box<dyn Error>>,
    past: Option<bool>,
    line: Line,
    // the longest round trip an offset of the clock is taken from, ms, and whether the gate only is written
    rtt_ms: Option<(i64, bool)>,
    // the living list's file and the coins held at the start (В-409)
    quiet: Option<(PathBuf, BTreeSet<u16>)>,
    // the settings' `lines`
    // the settings' `lines` and `lines_pick`
    (lines, pick): (Lines, u8),
) -> Result<(), Box<dyn Error>> {
    let (dir, spin, cpu, minutes) = (&o.dir, o.spin, o.cpu, o.minutes);
    // a split stands on two connections a group, whatever `--conns` says
    let conns = match lines {
        Lines::Split(n) => 2 * usize::from(n),
        Lines::SplitOurs(n) => 2 * usize::from(n) + 1,
        _ => o.conns,
    };
    let full = lines == Lines::FullOurs;
    let names: Vec<String> = contracts.iter().map(|c| c.name.clone()).collect();
    let mut sym = Symbols::default();
    for n in &names {
        sym.insert(n.as_bytes()).ok_or("the coin table is full")?;
    }
    // The list is read before the first connection: what it leaves out is never asked for.
    let skew = offset(&address)?.0;
    let quiet = quiet.map(|(file, held)| {
        let mut pool = Pool::new(file).remembering(dir.join("woken.tsv"));
        let today = (now_ns() + skew).div_euclid(DAY_MS * 1_000_000);
        let alarm = match pool.take(today) {
            (Took::Bad(words), _) => Some(words),
            _ => None,
        };
        (Quiet::new(pool, &mut contracts, &held), alarm)
    });
    let listened = heard(&contracts);
    if full && conns < 2 {
        return Err("lines full+ours needs --conns 2 or more".into());
    }
    let all = full.then(|| every(&contracts));
    // what the full line hears and we do not trade, or have left out
    let off: Option<Vec<u16>> = full.then(|| {
        let coins = (0u16..).zip(&contracts);
        coins
            .filter(|(_, c)| !c.crypto || c.out)
            .map(|(i, _)| i)
            .collect()
    });
    // our coins in groups by the day's trades; a coin left out now has its group for when it wakes
    let split = match lines {
        Lines::Split(n) | Lines::SplitOurs(n) => {
            let day = day_trades(&address).map_err(|e| format!("the day's trade counts: {e}"))?;
            let ours = contracts.iter().filter(|c| c.crypto);
            let counted = ours.map(|c| {
                (
                    c.name.clone(),
                    day.get(&c.name).copied().unwrap_or_default(),
                )
            });
            let groups = Groups::deal(n, counted.collect());
            write_groups(dir, &groups, &contracts, &day)?;
            Some(groups)
        }
        _ => None,
    };
    let of: Option<Vec<(u16, u8)>> = split.as_ref().map(|g| {
        let coins = (0u16..).zip(&contracts);
        coins
            .filter_map(|(i, c)| Some((i, g.of(&c.name)?)))
            .collect()
    });
    eprintln!(
        "{} coins, {} listened to, {conns} connections, spin {spin}{}",
        names.len(),
        listened.len(),
        if full {
            ", the first hears every contract"
        } else {
            ""
        }
    );

    // SAFETY: the handler only stores to an atomic.
    unsafe {
        let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        libc::signal(libc::SIGTERM, handler);
        libc::signal(libc::SIGINT, handler);
    }
    let shared = Arc::new(Shared::default());
    shared.offset_ns.store(skew, Ordering::Relaxed);
    if let Some((ms, only)) = rtt_ms {
        shared.judged_only.store(only, Ordering::Relaxed);
        shared.rtt_limit_ns.store(ms * 1_000_000, Ordering::Relaxed);
    }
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
    // `lines_pick`: a thread of its own compares candidates with what stands
    let (tap, picking) = if pick > 0 {
        let (tap, flags, tapped) = pick::tap();
        let (asks, asked) = channel();
        let (outcome, outcomes) = channel();
        let chooser = Chooser {
            address: address.clone(),
            flags: flags.clone(),
            tapped,
            shared: shared.clone(),
            measure: pick::MEASURE,
        };
        std::thread::Builder::new()
            .name("bot-pick".into())
            .spawn(move || chooser.run(asked, outcome))?;
        let picking = Picking::new(usize::from(pick), flags, asks, outcomes);
        (Some(tap), Some(picking))
    } else {
        (None, None)
    };
    let engine = first_thread(
        sym,
        core,
        producer,
        &shared,
        cmd_rx,
        (conns, spin, cpu),
        Feed {
            line,
            off,
            groups: of,
            tap,
        },
    )?;
    let (started, cpu_at_start) = (now_ns(), process_cpu_ns());

    let contracts = Arc::new(Mutex::new(contracts));
    if let Some(old_step) = past {
        let warm = Warm {
            address: address.clone(),
            contracts: contracts.clone(),
            dir: dir.clone(),
            shared: shared.clone(),
            cmds: cmd_tx.clone(),
            old_step,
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
    let quiet = quiet.map(|(q, alarm)| {
        if let Some(words) = alarm {
            eprintln!("alarm: {words}");
            let at_ns = now_ns() + skew;
            let _ = name_tx.send(Word::Line {
                at_ns,
                kind: "alarm",
                words,
            });
        }
        q
    });
    let slow = Slow {
        address,
        contracts,
        names: listened,
        full: all,
        split,
        conns,
        peers: vec![None; conns],
        shared: shared.clone(),
        cmds: cmd_tx,
        disk_names: name_tx,
        quiet,
        picking,
        best: Default::default(),
        record: dir.clone(),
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
        contracts: Arc::new(Mutex::new(contracts)),
        dir,
        shared,
        cmds,
        old_step: false,
    };
    let started = Instant::now();
    let core = std::thread::spawn(move || rx.iter().count());
    let (got, _) = warm.all()?;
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
    Feed {
        line,
        off,
        groups,
        tap,
    }: Feed,
) -> std::io::Result<std::thread::JoinHandle<std::io::Result<()>>> {
    // The core's memory is asked for here, before the start; the thread owns it to the end.
    let mut engine = Engine::new(sym, core, ring, shared.clone(), cmds, conns, spin);
    if let Line::Held(ms @ 1..) = line {
        engine = engine.with_line(line::Line::new(ms, line::ROOM));
    }
    if let Some(off) = off {
        engine = engine.with_full(off);
    }
    if let Some(groups) = groups {
        engine = engine.with_split(groups);
    }
    if let Some(tap) = tap {
        engine = engine.with_tap(tap);
    }
    let guard = StopOnExit(shared.clone());
    std::thread::Builder::new()
        .name("bot-engine".into())
        .spawn(move || {
            let _guard = guard;
            engine.run(cpu).finish()
        })
}

/// `groups.tsv` of the run's directory, written anew at each start: the group of each coin and the count it was dealt by.
fn write_groups(
    dir: &std::path::Path,
    groups: &Groups,
    contracts: &[Contract],
    day: &std::collections::HashMap<String, u64>,
) -> std::io::Result<()> {
    let mut text = "coin\tgroup\ttrades_24h\n".to_string();
    for c in contracts {
        if let Some(group) = groups.of(&c.name) {
            let trades = day.get(&c.name).copied().unwrap_or_default();
            text.push_str(&format!("{}\t{group}\t{trades}\n", c.name));
        }
    }
    for (group, (load, coins)) in groups.held().iter().enumerate() {
        println!("group {group}: {coins} coins, {load} trades in the last 24 h");
    }
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("groups.tsv"), text)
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
        Some(what @ ("drill" | "probe")) => drill(&a, what),
        Some("prepare") => prepare(&a),
        Some("warm") => warm(&a),
        Some("marketlot") => market_lot(),
        Some("joincheck") => match (a.0.get(1), a.0.get(2)) {
            (Some(s), Some(d)) => joincheck(s, d),
            _ => Err("joincheck SYMBOL YYYY-MM-DD".into()),
        },
        _ => Err("run | drill | probe | prepare | warm | marketlot | joincheck".into()),
    }
}
