//! The guard's own loop as a process (a made exchange, a real socket): a log that cannot be written, a machine that stood still.

use std::collections::VecDeque;
use std::io::{self, Write};
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use alpha_bot::types::{Ns, E8};
use alpha_bot_guard::{serve, Answer, Guard, Lane, Mark, Rest};
use alpha_bot_hands::pulse::{self, Pulse, BEAT_MAX};
use alpha_bot_hands::Tick;
use alpha_bot_net::clock::mono_ns;
use alpha_bot_wire::{Account, Key, Symbol};

const GUARD: &str = "PROC_GUARD";
const BOT: &str = "PROC_BOT";

/// One coin held until it is sold; every sale is a line of the file.
struct Made {
    log: PathBuf,
    held: bool,
    done: VecDeque<(Lane, io::Result<Answer>)>,
}

impl Rest for Made {
    fn start(&mut self, lane: Lane, method: &'static str, path: String) {
        if method == "POST" {
            self.held = false;
            let mut log = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.log)
                .unwrap();
            writeln!(log, "sold").unwrap();
        }
        let body = if path.contains("positionRisk") && self.held {
            r#"[{"symbol":"AUSDT","positionSide":"LONG","positionAmt":"5","entryPrice":"1"}]"#
        } else {
            "[]"
        };
        let answer = Answer {
            status: 200,
            body: body.into(),
            ..Answer::default()
        };
        self.done.push_back((lane, Ok(answer)));
    }

    fn done(&mut self) -> Option<(Lane, io::Result<Answer>)> {
        self.done.pop_front()
    }
}

fn account() -> Account {
    let mut der = vec![
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    der.extend([7; 32]);
    Account::new(b"MADEUPKEY", Key::ed25519_pkcs8(&der).unwrap(), true).unwrap()
}

fn now() -> Tick {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    Tick {
        at: Ns::try_from(since.as_nanos()).unwrap(),
        mono: mono_ns(),
    }
}

#[test]
fn role_guard() {
    let Some(dir) = std::env::var_os(GUARD).map(PathBuf::from) else {
        return;
    };
    let made = Made {
        log: dir.join("sold"),
        held: true,
        done: VecDeque::new(),
    };
    let mut guard = Guard::new(made, account(), 500 * E8);
    // as `main` does
    let mark = dir.join("mark");
    if let Some(kept) = Mark::load(&mark).unwrap() {
        guard.restore(kept, mono_ns());
    }
    let _ = std::fs::remove_file(dir.join("guard.sock"));
    let socket = UnixDatagram::bind(dir.join("guard.sock")).unwrap();
    serve(&mut guard, &socket, &mark, now).unwrap();
}

#[test]
fn role_bot() {
    let Some(dir) = std::env::var_os(BOT).map(PathBuf::from) else {
        return;
    };
    let mut p = pulse::Socket::open(&dir.join("bot.sock"), &dir.join("guard.sock")).unwrap();
    let mut last = 0;
    loop {
        // as the hands: a turn a ms, a pulse when the last is 100 ms old
        if mono_ns() - last >= pulse::BEAT_NS {
            last = mono_ns();
            let mut b = [0; BEAT_MAX];
            let name = [Symbol::new(b"AUSDT").unwrap()].into_iter();
            let (n, _) = pulse::write(&mut b, last, 1, name);
            let _ = p.beat(&b[..n]);
        }
        while let Some(reply) = p.reply() {
            if reply == pulse::Reply::Well {
                let _ = std::fs::write(dir.join("well"), "1");
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

struct Pair {
    dir: PathBuf,
    guard: Child,
    bot: Child,
}

impl Drop for Pair {
    fn drop(&mut self) {
        for c in [&mut self.guard, &mut self.bot] {
            let _ = c.kill();
            let _ = c.wait();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn child(role: &str, key: &str, dir: &Path, stderr: Stdio) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args([role, "--exact", "--nocapture", "--test-threads=1"])
        .env(key, dir)
        .stdout(Stdio::null())
        .stderr(stderr)
        .spawn()
        .unwrap()
}

fn until(what: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(10);
    while !what() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    what()
}

/// A guard and a bot that has been heard.
fn pair(name: &str, stderr: Stdio) -> Pair {
    let dir = std::env::temp_dir().join(format!("guard-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let guard = child("role_guard", GUARD, &dir, stderr);
    assert!(until(|| dir.join("guard.sock").exists()), "no guard");
    let bot = child("role_bot", BOT, &dir, Stdio::null());
    let pair = Pair { dir, guard, bot };
    assert!(until(|| pair.dir.join("mark").exists()), "not armed");
    std::thread::sleep(Duration::from_millis(500));
    pair
}

fn sold(p: &Pair) -> bool {
    p.dir.join("sold").exists()
}

#[test]
fn a_full_log_does_not_stop_the_guard() {
    if std::env::var_os(GUARD).is_some() || std::env::var_os(BOT).is_some() {
        return;
    }
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let mut p = pair("full", full.into());
    assert!(!sold(&p), "sold beside a living bot");
    p.bot.kill().unwrap();
    p.bot.wait().unwrap();
    assert!(until(|| sold(&p)), "not sold");
    std::thread::sleep(Duration::from_millis(500));
    assert!(p.guard.try_wait().unwrap().is_none(), "the guard is dead");
}

#[test]
fn a_machine_that_stood_still_sells_nothing() {
    if std::env::var_os(GUARD).is_some() || std::env::var_os(BOT).is_some() {
        return;
    }
    for both in [true, false] {
        let pairs: Vec<Pair> = (0..5)
            .map(|i| pair(&format!("p{both}{i}"), Stdio::null()))
            .collect();
        let ids: Vec<String> = pairs
            .iter()
            .flat_map(|p| {
                let bot = both.then(|| p.bot.id());
                [Some(p.guard.id()), bot].into_iter().flatten()
            })
            .map(|id| id.to_string())
            .collect();
        for signal in ["-STOP", "-CONT"] {
            let kill = Command::new("kill").arg(signal).args(&ids).status();
            assert!(kill.unwrap().success());
            std::thread::sleep(Duration::from_millis(2_000));
        }
        let sellers = pairs.iter().filter(|p| sold(p)).count();
        assert_eq!(sellers, 0, "both stopped: {both}");
    }
}

/// The guard replaced beside a living bot, at once and after a pause: the bot's socket finds the new one, nothing is sold.
#[test]
fn a_guard_started_again_beside_a_living_bot_sells_nothing() {
    if std::env::var_os(GUARD).is_some() || std::env::var_os(BOT).is_some() {
        return;
    }
    for pause in [0, 2_000] {
        let mut p = pair(&format!("again{pause}"), Stdio::null());
        p.guard.kill().unwrap();
        p.guard.wait().unwrap();
        std::thread::sleep(Duration::from_millis(pause));
        std::fs::remove_file(p.dir.join("well")).unwrap();
        p.guard = child("role_guard", GUARD, &p.dir, Stdio::null());
        assert!(until(|| p.dir.join("well").exists()), "{pause}: not heard");
        std::thread::sleep(Duration::from_millis(2_000));
        assert!(!sold(&p), "{pause}: two sellers");
        p.bot.kill().unwrap();
        p.bot.wait().unwrap();
        assert!(until(|| sold(&p)), "{pause}: not sold");
    }
}

/// The disk under the mark does not come back (a pipe nobody reads in place of the file written beside): the sale goes on.
#[test]
fn a_disk_that_hangs_holds_no_close() {
    if std::env::var_os(GUARD).is_some() || std::env::var_os(BOT).is_some() {
        return;
    }
    let mut p = pair("disk", Stdio::null());
    let fifo = p.dir.join("mark.new");
    let _ = std::fs::remove_file(&fifo);
    assert!(Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    let from = Instant::now();
    p.bot.kill().unwrap();
    p.bot.wait().unwrap();
    assert!(until(|| sold(&p)), "not sold");
    assert!(from.elapsed() < Duration::from_millis(2_000));
}
