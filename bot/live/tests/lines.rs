//! The built program over the made exchange: `lines ours`, `lines full+ours` and `lines split N`, cut lines, and the sums of
//! `lines-DATE.tsv` against the minutes' count of prints.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used)]

#[path = "../../guard/tests/fake/mod.rs"]
mod fake;
#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;
#[path = "made/mex.rs"]
mod mex;

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const BOT: &str = env!("CARGO_BIN_EXE_alpha-bot-live");

/// The joined text of the run's files that start with `prefix`, their heads left out.
fn rows(dir: &Path, prefix: &str) -> Vec<Vec<String>> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
        .map(|e| e.path())
        .collect();
    files.sort();
    files
        .iter()
        .flat_map(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            let rows = text.lines().skip(1);
            rows.map(|l| l.split('\t').map(str::to_string).collect())
                .collect::<Vec<Vec<String>>>()
        })
        .collect()
}

struct Line {
    listen: Vec<String>,
    prints: u64,
    first: u64,
    bytes: u64,
    reconnects: u64,
    addresses: usize,
}

/// A run of the feed alone over three coins, the third no crypto contract; the first connection is cut half way.
fn run(lines: &str) -> (Vec<Line>, u64, u64) {
    let dir = std::env::temp_dir().join(format!(
        "alpha-lines-{}-{}",
        std::process::id(),
        lines.len()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (port, made) = mex::start(&dir, 3);
    mex::not_ours(&made, 2);
    let at = format!("127.0.0.1:{port}");
    let settings = format!(
        "max_out_usd 100\napi {at}\nstream {at}\nrest {at}\narchive {at}\nguard /nowhere\nroot_cert cert.der\n{lines}"
    );
    std::fs::write(dir.join("settings"), settings).unwrap();
    let said = std::fs::File::create(dir.join("out")).unwrap();
    let mut child = Command::new(BOT)
        .args([
            "run",
            "--dir",
            "rec",
            "--settings",
            "settings",
            "--feed-only",
        ])
        .current_dir(&dir)
        .stdout(Stdio::from(said.try_clone().unwrap()))
        .stderr(said)
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_secs(5));
    mex::cut_first(&made);
    std::thread::sleep(Duration::from_secs(5));
    // SAFETY: the signal goes to our own child, not yet waited for.
    unsafe { libc::kill(i32::try_from(child.id()).unwrap(), libc::SIGTERM) };
    let ended = child.wait().unwrap();
    let out = std::fs::read_to_string(dir.join("out")).unwrap();
    assert!(ended.success(), "{out}");

    let written = rows(&dir.join("rec"), "lines-");
    assert!(!written.is_empty(), "{out}");
    let mut seen: Vec<Line> = Vec::new();
    let mut addresses = vec![std::collections::BTreeSet::new(); 2];
    let mut share = std::collections::BTreeMap::<String, f64>::new();
    for r in &written {
        assert_eq!(r.len(), 18, "{r:?}");
        let slot: usize = r[1].parse().unwrap();
        while seen.len() <= slot {
            seen.push(Line {
                listen: Vec::new(),
                prints: 0,
                first: 0,
                bytes: 0,
                reconnects: 0,
                addresses: 0,
            });
        }
        let l = &mut seen[slot];
        if !l.listen.contains(&r[2]) {
            l.listen.push(r[2].clone());
        }
        if r[3] != "-" {
            addresses[slot].insert(r[3].clone());
            assert_eq!(r[3], at, "{r:?}");
        }
        l.prints += r[4].parse::<u64>().unwrap();
        l.first += r[5].parse::<u64>().unwrap();
        *share.entry(r[0].clone()).or_default() += r[6].parse::<f64>().unwrap();
        l.bytes += r[7].parse::<u64>().unwrap();
        l.reconnects += r[15].parse::<u64>().unwrap();
    }
    for (l, a) in seen.iter_mut().zip(&addresses) {
        l.addresses = a.len();
    }
    for (second, s) in share {
        assert!(s == 0.0 || (s - 1.0).abs() < 0.002, "{second}: {s}");
    }
    let minutes: u64 = rows(&dir.join("rec"), "minutes-")
        .iter()
        .map(|r| r[1].parse::<u64>().unwrap())
        .sum();
    let first = seen.iter().map(|l| l.first).sum();
    let _ = std::fs::remove_dir_all(&dir);
    (seen, first, minutes)
}

#[test]
fn both_settings_a_cut_line_and_the_sums() {
    for (setting, listen) in [
        ("", ["ours", "ours"]),
        ("lines full+ours\n", ["full", "ours"]),
    ] {
        let (lines, first, minutes) = run(setting);
        assert_eq!(lines.len(), 2, "{setting}");
        // every print that went on to the core was first on one line
        assert_eq!(first, minutes, "{setting}");
        assert!(first > 100, "{setting}: {first}");
        for (l, want) in lines.iter().zip(listen) {
            // a line keeps its list through a reconnect
            assert_eq!(l.listen, [want], "{setting}");
            assert!(l.bytes > l.prints * 100 && l.addresses == 1, "{setting}");
        }
        assert!(lines[0].reconnects >= 1, "{setting}: the cut line");
        assert_eq!(lines[1].reconnects, 0, "{setting}");
        // two of the three coins are ours
        let ratio = lines[0].prints as f64 / lines[1].prints as f64;
        if setting.is_empty() {
            assert!((0.5..1.1).contains(&ratio), "{ratio}");
        } else {
            assert!((1.0..1.7).contains(&ratio), "{ratio}");
        }
    }
}

/// A run of the feed alone with `lines split N` (`ours`: `split N+ours`) over eight coins; `cut` lines are cut half way,
/// the first of them group 0's.
fn split(groups: usize, cut: usize, ours: bool) {
    let plus = if ours { "+ours" } else { "" };
    let conns = 2 * groups + usize::from(ours);
    let dir = std::env::temp_dir().join(format!(
        "alpha-split-{}-{groups}-{cut}{plus}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (port, made) = mex::start(&dir, 8);
    // the feed sends a line only what it asked for
    mex::only_asked(&made);
    let at = format!("127.0.0.1:{port}");
    let settings = format!(
        "max_out_usd 100\napi {at}\nstream {at}\nrest {at}\narchive {at}\nguard /nowhere\nroot_cert cert.der\nlines split {groups}{plus}\n"
    );
    std::fs::write(dir.join("settings"), settings).unwrap();
    let said = std::fs::File::create(dir.join("out")).unwrap();
    let mut child = Command::new(BOT)
        .args([
            "run",
            "--dir",
            "rec",
            "--settings",
            "settings",
            "--feed-only",
        ])
        .current_dir(&dir)
        .stdout(Stdio::from(said.try_clone().unwrap()))
        .stderr(said)
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_secs(8));
    for _ in 0..cut {
        mex::cut_first(&made);
    }
    std::thread::sleep(Duration::from_secs(6));
    // SAFETY: the signal goes to our own child, not yet waited for.
    unsafe { libc::kill(i32::try_from(child.id()).unwrap(), libc::SIGTERM) };
    let ended = child.wait().unwrap();
    let out = std::fs::read_to_string(dir.join("out")).unwrap();
    assert!(ended.success(), "{out}");
    let rec = dir.join("rec");

    // every coin has its group, the busiest spread first
    let dealt = std::fs::read_to_string(rec.join("groups.tsv")).unwrap();
    let group_of: std::collections::BTreeMap<&str, &str> = dealt
        .lines()
        .skip(1)
        .map(|l| {
            let mut f = l.split('\t');
            (f.next().unwrap(), f.next().unwrap())
        })
        .collect();
    assert_eq!(group_of.len(), 8, "{dealt}");
    assert_eq!(
        (group_of["C000USDT"], group_of["C001USDT"]),
        ("0", "1"),
        "{dealt}"
    );

    let written = rows(&rec, "lines-");
    let mut lines = std::collections::BTreeSet::new();
    let mut share = std::collections::BTreeMap::<(String, String), f64>::new();
    let mut first = 0;
    for r in &written {
        let slot: usize = r[1].parse().unwrap();
        if slot < 2 * groups {
            assert_eq!(r[2], format!("g{}", slot / 2), "{r:?}");
        } else {
            assert_eq!(r[2], "ours", "{r:?}");
        }
        lines.insert(slot);
        *share.entry((r[0].clone(), r[2].clone())).or_default() += r[6].parse::<f64>().unwrap();
        first += r[5].parse::<u64>().unwrap();
    }
    assert_eq!(
        lines.into_iter().collect::<Vec<_>>(),
        (0..conns).collect::<Vec<_>>()
    );
    // `first_share` is within the group; with `+ours` what the pair leaves to one is what `ours` brought first
    for (at, s) in share {
        if ours {
            assert!(s < 1.002, "{at:?}: {s}");
        } else {
            assert!(s == 0.0 || (s - 1.0).abs() < 0.002, "{at:?}: {s}");
        }
    }
    let minutes: u64 = rows(&rec, "minutes-")
        .iter()
        .map(|r| r[1].parse::<u64>().unwrap())
        .sum();
    assert_eq!(first, minutes, "{out}");
    assert!(first > 300, "{first}");
    let events: String = std::fs::read_dir(&rec)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("events-"))
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect();
    let lost: Vec<String> = rows(&rec, "missing-")
        .iter()
        .map(|r| r[1].clone())
        .collect();
    if cut < 2 {
        assert!(lost.is_empty(), "{lost:?}\n{events}");
        assert!(!events.contains("\tgroup "), "{events}");
    } else if ours {
        // `ours` carries the group: nothing is lost, nothing is shut, no alarm
        assert!(lost.is_empty(), "{lost:?}\n{events}");
        assert!(!events.contains("both lines gone"), "{events}");
        assert!(
            events.contains("\tgroup 0\tboth its own lines are gone"),
            "{events}"
        );
        assert!(
            events.contains("\tgroup 0\ta line stands again"),
            "{events}"
        );
        assert!(!events.contains("\tgroup 1\t"), "{events}");
    } else {
        // only the coins of the cut group lost anything, and they alone were shut
        assert!(!lost.is_empty(), "{events}");
        assert!(lost.iter().all(|c| group_of[c.as_str()] == "0"), "{lost:?}");
        assert!(
            events.contains("\talarm\tgroup 0: both lines gone"),
            "{events}"
        );
        assert!(
            events.contains("\tgroup 0\ta line stands again"),
            "{events}"
        );
        assert!(!events.contains("\tgroup 1\t"), "{events}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_split_of_two_and_of_four_hears_every_print_once() {
    split(2, 0, false);
    split(4, 0, false);
    split(2, 0, true);
    split(4, 0, true);
}

#[test]
fn a_split_loses_nothing_with_one_line_cut_and_shuts_one_group_with_both() {
    split(2, 1, false);
    split(2, 2, false);
    split(2, 2, true);
}
