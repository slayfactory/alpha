//! `alpha-botpage`: the page «Бот»'s JSON files, made anew every few seconds.
//!
//! `--srv DIR` the check without money at full size (read only); `--run DIR` the Tokyo machine's run folders (`dry/`, `live/`),
//! filled by `--pull user@host:/` with `--key FILE` when given; `--cmp DIR` the compared days (`dry/DATE/`, `tokyo/DATE/`,
//! `live/DATE/`); `--out DIR` beside the page; `--every SEC`; `--once` = one round.
//! The trades' chart files (`--out`/charts) are made from `--store A,B` tick stores, else from the exchange's public
//! `aggTrades`, kept in `--tape DIR`.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use alpha_botpage::chart::{jobs, Job};
use alpha_botpage::maker::Maker;
use alpha_botpage::report::Folder;
use alpha_botpage::{report, Days};
use serde_json::{json, Value};

/// The account's money at a run's start, $: the orders of 20 $ and the full size.
const LIVE_USD: f64 = 100.0;
const FULL_USD: f64 = 500.0;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The run folders of the other machine, by a key that can only read them: the growing files by their tails, the two that
/// are written anew whole; the prints of each send stay there.
fn pull(from: &str, key: &str, to: &Path) -> bool {
    let ssh = format!(
        "ssh -i {key} -o BatchMode=yes -o ConnectTimeout=5 -o ServerAliveInterval=3 -o ControlMaster=auto \
         -o ControlPath={}/ssh-%C -o ControlPersist=60",
        to.parent().unwrap_or(to).display()
    );
    let tails = [
        "--append",
        "--exclude=state.txt",
        "--exclude=risk.tsv",
        "--exclude=sends-*",
        "--exclude=*.sock",
        "--exclude=*.tmp",
        "--exclude=*.key",
        "--exclude=*.pem",
    ];
    let whole = [
        "--include=*/",
        "--include=state.txt",
        "--include=risk.tsv",
        "--exclude=*",
    ];
    // side by side: each is some ten trips to Tokyo and back
    let started = [&tails[..], &whole[..]].map(|filter| {
        Command::new("rsync")
            .args(["-a", "--timeout=8", "-e", &ssh])
            .args(filter)
            .arg(from)
            .arg(to)
            .spawn()
    });
    let done = started.map(|c| c.and_then(|mut c| c.wait()).is_ok_and(|s| s.success()));
    done.iter().all(|&ok| ok)
}

/// Written beside and renamed: a reader of the page never sees half a file.
fn write(out: &Path, name: &str, json: &Value) -> io::Result<()> {
    let tmp = out.join(format!(".{name}.tmp"));
    std::fs::write(&tmp, json.to_string())?;
    std::fs::rename(&tmp, out.join(format!("{name}.json")))
}

struct Source {
    name: &'static str,
    dir: PathBuf,
    money: bool,
    pulled: bool,
    folder: Option<Folder>,
    charts: Vec<Job>,
}

impl Source {
    fn json(&mut self, cmp: &Path, pulled_ms: Option<i64>) -> io::Result<Value> {
        let now = now_ms();
        let mut out = if self.dir.is_dir() {
            let folder = self.folder.get_or_insert_with(|| Folder::new(&self.dir));
            folder.refresh()?;
            let start = if self.money { LIVE_USD } else { FULL_USD };
            let state = folder.state();
            let days = Days::read(&cmp.join(self.name));
            self.charts = jobs(self.name, &folder.run, &days);
            report(&folder.run, state.as_ref(), self.money, start, now, &days)
        } else {
            self.folder = None;
            self.charts.clear();
            json!({"absent": true, "generated_ms": now, "money": self.money})
        };
        if let Some(o) = out.as_object_mut().filter(|_| self.pulled) {
            o.insert("pulled".into(), json!(true));
            o.insert("pulled_ms".into(), json!(pulled_ms));
        }
        Ok(out)
    }
}

fn run() -> Result<(), String> {
    let mut args = BTreeMap::new();
    let mut once = false;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        if a == "--once" {
            once = true;
            continue;
        }
        let value = it.next().ok_or(format!("{a} wants a value"))?;
        args.insert(a, value);
    }
    let path = |k: &str| {
        args.get(k)
            .map(PathBuf::from)
            .ok_or(format!("{k} is not given"))
    };
    let (srv, runs, out, cmp) = (
        path("--srv")?,
        path("--run")?,
        path("--out")?,
        path("--cmp")?,
    );
    let every = args.get("--every").map_or(Ok(1), |v| v.parse::<u64>());
    let every = Duration::from_secs(every.map_err(|e| format!("--every: {e}"))?);
    let from = args.get("--pull").zip(args.get("--key"));
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut sources = [
        ("dry", srv, false, false),
        ("tokyo", runs.join("dry"), false, from.is_some()),
        ("live", runs.join("live"), true, from.is_some()),
    ]
    .map(|(name, dir, money, pulled)| Source {
        name,
        dir,
        money,
        pulled,
        folder: None,
        charts: Vec::new(),
    });
    let todo = Arc::new(Mutex::new(Vec::new()));
    if !once {
        let tape = path("--tape")?;
        let stores = args
            .get("--store")
            .map_or_else(Vec::new, |s| s.split(',').map(PathBuf::from).collect());
        Maker::new(out.join("charts"), tape, stores).spawn(Arc::clone(&todo));
    }
    let mut pulled_ms = None;
    loop {
        if let Some((from, key)) = from {
            let asked = now_ms();
            if pull(from, key, &runs) {
                pulled_ms = Some(asked);
            }
        }
        for s in &mut sources {
            // one run that cannot be read keeps its old file, which the page shows as old
            match s.json(&cmp, pulled_ms) {
                Ok(json) => {
                    write(&out, s.name, &json).map_err(|e| format!("{}: {e}", out.display()))?;
                }
                Err(e) => eprintln!("{}: {e}", s.dir.display()),
            }
        }
        if let Ok(mut todo) = todo.lock() {
            *todo = sources.iter().flat_map(|s| s.charts.clone()).collect();
        }
        if once {
            return Ok(());
        }
        std::thread::sleep(every);
    }
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
