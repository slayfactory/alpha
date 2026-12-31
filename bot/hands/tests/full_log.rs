//! A log that cannot be written kills no thread of the bot: a process of its own with its stderr on `/dev/full`.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use alpha_bot_hands::link::{Got, Maker as _, Want};
use alpha_bot_hands::real::{Disk, Hosts, Maker};
use alpha_bot_hands::state::State;
use alpha_bot_wire::{say, Coins};

const ROLE: &str = "FULL_LOG_ROLE";

/// Two failures of each of the threads that write to the log: a thread that died at the first answers no second.
#[test]
fn role() {
    if std::env::var_os(ROLE).is_none() {
        return;
    }
    let nobody = ("127.0.0.1".to_string(), 1);
    let hosts = Hosts {
        api: nobody.clone(),
        stream: nobody.clone(),
        rest: nobody,
        tls: alpha_bot_net::http::tls_config().unwrap(),
    };
    let mut maker = Maker::start(hosts, b"MADEUPKEY").unwrap();
    let wait = |what: &mut dyn FnMut() -> bool| {
        let end = Instant::now() + Duration::from_secs(10);
        while !what() {
            assert!(Instant::now() < end, "a thread is dead");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    for _ in 0..2 {
        assert!(maker.want(Want::Api(0)));
        wait(&mut || matches!(maker.got(), Some(Got::Failed(..))));
    }
    let disk = Disk::start("/nowhere/at/all".into(), Coins::default()).unwrap();
    for _ in 0..2 {
        wait(&mut || disk.offer(&State::default()));
        std::thread::sleep(Duration::from_millis(100));
        assert!(!disk.healthy());
    }
    say!("one more");
    assert!(alpha_bot_wire::say::lost() >= 4);
    // the test's own words go to stdout: this is how the parent knows it got here
    println!("alive");
}

#[test]
fn a_full_log_kills_nothing() {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["role", "--exact", "--nocapture", "--test-threads=1"])
        .env(ROLE, "1")
        .stdout(Stdio::piped())
        .stderr(full)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("alive"));
}
