//! TK-1125, В-378: the way of a request to Binance USD-M futures and back, from one machine, without any order.
//!
//! Two kept-alive lines, public and unsigned only: `GET /fapi/v1/time` and `ticker.price` on `ws-fapi`. Per request one row of `probe.tsv`: the send
//! stamp, the kernel's receive stamp of the first byte of the answer, the gate's `serverTime`. A trade stream of the pool's coins starts a burst when a
//! coin jumps or crowds (`trigger`), and leaves the stamps of every print (`prints-*.tsv.zst`). `read` gives the tables. Page: `kb/task/TK-1125/tokyo-probe.md`.

mod lines;
mod read;
mod trigger;
mod wire;

#[cfg(test)]
mod tests;

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use clap::Args;
use serde_json::{json, Value};

pub use read::{read, ReadArgs};

/// The marker a refusal leaves: while it is there, the probe sends nothing.
const REFUSED: &str = "REFUSED";
const HEADER: &str =
    "line\tkind\tseq\tcoin\tmoment_ms\tsend_ns\trecv_ns\tserver_ms\tstatus\tweight\tip\n";

#[derive(Debug, Args)]
pub struct ProbeArgs {
    /// Directory of `probe.tsv`, `probe-events.jsonl` and `prints-*.tsv.zst`.
    #[arg(long)]
    pub out: PathBuf,
    /// The coins of the trade stream: `{"pool": [...]}`, the recorder's file.
    #[arg(long)]
    pub pool_file: PathBuf,
    /// Stop after this time; 0 = run until killed.
    #[arg(long, default_value_t = 0)]
    pub duration_s: u64,
    /// Between two requests of a line outside bursts (500 = 2 a second), not below 500.
    #[arg(long, default_value_t = 500)]
    pub period_ms: u64,
    /// The symbol `ticker.price` asks for.
    #[arg(long, default_value = "BTCUSDT")]
    pub symbol: String,
    /// Feed a synthetic jump of the coin `TEST` after this many seconds (the dry run).
    #[arg(long)]
    pub feed_test_s: Option<u64>,
}

fn now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_nanos()).ok())
        .unwrap_or(0)
}

fn now_ms() -> i64 {
    now_ns() / 1_000_000
}

/// One request.
pub struct Row<'a> {
    pub line: &'a str,
    /// `(number inside the burst, coin, moment)`; `None` = the steady rate.
    pub burst: Option<(u32, &'a str, i64)>,
    pub send_ns: i64,
    pub recv_ns: i64,
    pub server_ms: Option<i64>,
    pub status: u16,
    pub weight: Option<i64>,
    pub ip: &'a str,
}

impl Row<'_> {
    fn tsv(&self) -> String {
        let (kind, seq, coin, moment) = match self.burst {
            Some((i, c, t)) => ("burst", i.to_string(), c, t.to_string()),
            None => ("base", String::new(), "", String::new()),
        };
        let opt = |v: Option<i64>| v.map_or_else(String::new, |x| x.to_string());
        format!(
            "{}\t{kind}\t{seq}\t{coin}\t{moment}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            self.line,
            self.send_ns,
            self.recv_ns,
            opt(self.server_ms),
            self.status,
            opt(self.weight),
            self.ip
        )
    }
}

/// What the threads share: the two files, the stop, the deadline.
pub struct Shared {
    rows: Mutex<File>,
    events: Mutex<File>,
    pub stop: AtomicBool,
    deadline: Option<Instant>,
    refused: PathBuf,
}

impl Shared {
    fn open(out: &Path, duration_s: u64) -> anyhow::Result<Self> {
        std::fs::create_dir_all(out)?;
        let file = |name: &str| {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(out.join(name))
        };
        let mut rows = file("probe.tsv")?;
        if rows.metadata()?.len() == 0 {
            rows.write_all(HEADER.as_bytes())?;
        }
        Ok(Self {
            rows: Mutex::new(rows),
            events: Mutex::new(file("probe-events.jsonl")?),
            stop: AtomicBool::new(false),
            deadline: (duration_s > 0).then(|| Instant::now() + Duration::from_secs(duration_s)),
            refused: out.join(REFUSED),
        })
    }

    pub fn alive(&self) -> bool {
        !self.stop.load(Relaxed) && self.deadline.is_none_or(|d| Instant::now() < d)
    }

    /// Sleep, but leave at once when the run ends.
    pub fn sleep(&self, d: Duration) {
        let end = Instant::now() + d;
        while self.alive() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn append(file: &Mutex<File>, line: &str) {
        let mut f = file
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Err(e) = f.write_all(line.as_bytes()) {
            eprintln!("probe: write failed: {e}");
        }
    }

    pub fn row(&self, r: &Row<'_>) {
        Self::append(&self.rows, &r.tsv());
    }

    pub fn event(&self, what: &str, mut v: Value) {
        if let Some(m) = v.as_object_mut() {
            m.insert("ts_ms".into(), json!(now_ms()));
            m.insert("event".into(), json!(what));
        }
        println!("{v}");
        Self::append(&self.events, &format!("{v}\n"));
    }

    /// The exchange refused: every thread stops and the marker keeps a restart from asking again.
    pub fn refuse(&self, line: &str, status: u16) {
        self.stop.store(true, Relaxed);
        self.event("refused", json!({"line": line, "status": status}));
        if let Err(e) = std::fs::write(&self.refused, format!("{line} {status} {}\n", now_ms())) {
            eprintln!("probe: {}: {e}", self.refused.display());
        }
    }
}

fn load_pool(path: &Path) -> anyhow::Result<Vec<String>> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let pool: Vec<String> = v
        .get("pool")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    anyhow::ensure!(!pool.is_empty(), "{}: no coins in `pool`", path.display());
    Ok(pool)
}

pub fn run(args: &ProbeArgs) -> anyhow::Result<()> {
    let marker = args.out.join(REFUSED);
    if marker.exists() {
        println!(
            "probe: {} is there, the exchange refused earlier - nothing is sent",
            marker.display()
        );
        return Ok(());
    }
    let pool = load_pool(&args.pool_file)?;
    let sh = Shared::open(&args.out, args.duration_s)?;
    let period = Duration::from_millis(args.period_ms.max(500));
    let mut prints = lines::Prints::create(&args.out)?;
    let (rest_tx, rest_rx) = channel();
    let (ws_tx, ws_rx) = channel();
    sh.event(
        "start",
        json!({"coins": pool.len(), "period_ms": args.period_ms.max(500), "version": super::VERSION}),
    );
    let (symbol, shared) = (args.symbol.as_str(), &sh);
    std::thread::scope(|s| {
        // The receiver moves into its line: it is not shared.
        s.spawn(move || {
            lines::run_line(lines::LineKind::Rest, symbol, period, &rest_rx, shared);
        });
        s.spawn(move || lines::run_line(lines::LineKind::Ws, symbol, period, &ws_rx, shared));
        let mut trigger = lines::Trigger {
            detector: trigger::Detector::default(),
            gate: trigger::BurstGate::default(),
            lines: vec![rest_tx, ws_tx],
            sh: &sh,
        };
        lines::run_feed(
            &pool,
            &mut trigger,
            &mut prints,
            args.feed_test_s.map(Duration::from_secs),
        );
    });
    prints.finish()?;
    sh.event("end", json!({"refused": marker.exists()}));
    Ok(())
}
