//! The stage clock of one `retune run` pass (TK-1125 engine speed): the wall and the process CPU seconds of each stage (context load, the coin loop, the marks, the dump, the book), summed over the blocks.
//!
//! `cpu / wall / threads` of a stage is its busy share: a stage at 1 / 8 keeps one core of eight working. The rows are printed at the end of the pass and written to `run.json` (`stages_s`); they change no result.

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Clock {
    t: Instant,
    cpu: f64,
    /// (stage, wall s, process cpu s), in the order of the first lap of the stage
    rows: Vec<(String, f64, f64)>,
}

fn clock() -> &'static Mutex<Clock> {
    static C: OnceLock<Mutex<Clock>> = OnceLock::new();
    C.get_or_init(|| {
        Mutex::new(Clock {
            t: Instant::now(),
            cpu: cpu_s(),
            rows: Vec::new(),
        })
    })
}

/// The CPU seconds (user + system) the process has used, from `/proc/self/stat` (100 ticks a second); 0 where the file is not there.
pub(super) fn cpu_s() -> f64 {
    let Ok(s) = std::fs::read_to_string("/proc/self/stat") else {
        return 0.0;
    };
    // fields after the command name (the last `)`): state ppid pgrp session tty tpgid flags minflt cminflt majflt cmajflt utime stime
    let Some(rest) = s.rsplit_once(')').map(|(_, r)| r) else {
        return 0.0;
    };
    let f: Vec<&str> = rest.split_whitespace().collect();
    let tick = |i: usize| f.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    (tick(11) + tick(12)) / 100.0
}

/// Starts the clock (the first lap is measured from here).
pub(super) fn start() {
    if let Ok(mut c) = clock().lock() {
        c.t = Instant::now();
        c.cpu = cpu_s();
    }
}

/// Closes the stage `name` that began at the previous lap and begins the next one; a stage lapped again (one per block) is summed.
pub(super) fn lap(name: &str) {
    let Ok(mut c) = clock().lock() else { return };
    let (wall, cpu) = (c.t.elapsed().as_secs_f64(), cpu_s());
    let d_cpu = cpu - c.cpu;
    c.t = Instant::now();
    c.cpu = cpu;
    match c.rows.iter_mut().find(|r| r.0 == name) {
        Some(r) => {
            r.1 += wall;
            r.2 += d_cpu;
        }
        None => c.rows.push((name.to_string(), wall, d_cpu)),
    }
}

/// `stages_s` of run.json: stage -> {wall, cpu}.
pub(super) fn json() -> serde_json::Value {
    let mut m = serde_json::Map::new();
    if let Ok(c) = clock().lock() {
        for (n, w, p) in &c.rows {
            m.insert(n.clone(), serde_json::json!({"wall": w, "cpu": p}));
        }
    }
    serde_json::Value::Object(m)
}

/// One line per stage: wall, cpu, and the busy share of `threads` cores.
pub(super) fn print(threads: usize) {
    let Ok(c) = clock().lock() else { return };
    let total: f64 = c.rows.iter().map(|r| r.1).sum();
    let n = f64::from(u32::try_from(threads.max(1)).unwrap_or(1));
    for (name, w, p) in &c.rows {
        let busy = if *w > 0.0 { 100.0 * p / (w * n) } else { 0.0 };
        eprintln!(
            "retune: stage {name}: wall {w:.2} s ({:.0} % of the pass), cpu {p:.2} s, busy {busy:.0} % of {threads} threads",
            if total > 0.0 { 100.0 * w / total } else { 0.0 }
        );
    }
}
