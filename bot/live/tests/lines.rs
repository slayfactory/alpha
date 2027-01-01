//! The built program over the made exchange: `lines ours` and `lines full+ours`, a cut line, and the sums of `lines-DATE.tsv`
//! against the minutes' count of prints.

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
