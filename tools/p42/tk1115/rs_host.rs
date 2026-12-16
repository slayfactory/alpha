// TK-1115 part L: the host of a `feature.rs` snippet. `idea_lib.py feat` pastes the snippet at the marker below, compiles the result with `rustc -O` (no cargo, no crate of the engine) and runs it
// on the windows' signal files. The snippet defines
//     fn feature(w: &Win) -> Vec<(String, Vec<f64>)>
// one vector of `w.n()` values per column (f64::NAN = unknown); `w` has the signals of one window sorted by (sig_ms, sym): `sym`, `sig_ms` (ms from the grid start, the engine's), `t0_ms`
// (epoch ms of the grid start) and `cols` (the value columns known at the signal, NaN = unknown). A value may use only data that end at the signal of its own row.
// Host protocol: argv[1] = a jobs file, one job a line `in.tsv<TAB>out.csv<TAB>window<TAB>t0_ms`; `in.tsv` = `sym<TAB>sig_ms<TAB>col…` with a header, an empty cell = NaN; `out.csv` = the engine's ftab text.
use std::collections::HashMap;
use std::fs;
use std::io::Write;

pub struct Win {
    pub window: String,
    pub t0_ms: i64,
    pub sym: Vec<String>,
    pub sig_ms: Vec<i64>,
    pub cols: HashMap<String, Vec<f64>>,
}

impl Win {
    pub fn n(&self) -> usize {
        self.sig_ms.len()
    }
    pub fn sig_epoch_ms(&self, i: usize) -> i64 {
        self.t0_ms + self.sig_ms[i]
    }
}

// @@SNIPPET@@

fn read_win(path: &str, window: &str, t0_ms: i64) -> Win {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().expect("empty input").split('\t').collect();
    let mut w = Win {
        window: window.to_string(),
        t0_ms,
        sym: Vec::new(),
        sig_ms: Vec::new(),
        cols: HashMap::new(),
    };
    for h in head.iter().skip(2) {
        w.cols.insert((*h).to_string(), Vec::new());
    }
    for l in lines {
        if l.is_empty() {
            continue;
        }
        let f: Vec<&str> = l.split('\t').collect();
        w.sym.push(f[0].to_string());
        w.sig_ms.push(f[1].parse().expect("sig_ms"));
        for (i, h) in head.iter().enumerate().skip(2) {
            let x = match f.get(i) {
                Some(s) if !s.trim().is_empty() => s.trim().parse::<f64>().unwrap_or(f64::NAN),
                _ => f64::NAN,
            };
            w.cols.get_mut(*h).unwrap().push(x);
        }
    }
    w
}

fn main() {
    let jobs = fs::read_to_string(std::env::args().nth(1).expect("jobs file")).expect("jobs file");
    for line in jobs.lines().filter(|l| !l.is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        let w = read_win(f[0], f[2], f[3].parse().expect("t0_ms"));
        let cols = feature(&w);
        let mut out = fs::File::create(f[1]).unwrap_or_else(|e| panic!("{}: {e}", f[1]));
        let mut s = String::from("sym,sig_ms");
        for (n, v) in &cols {
            assert_eq!(v.len(), w.n(), "column {n}: {} values for {} rows", v.len(), w.n());
            s.push(',');
            s.push_str(n);
        }
        s.push('\n');
        for i in 0..w.n() {
            s.push_str(&format!("{},{}", w.sym[i], w.sig_ms[i]));
            for (_, v) in &cols {
                s.push(',');
                if v[i].is_finite() {
                    s.push_str(&format!("{}", v[i]));
                }
            }
            s.push('\n');
        }
        out.write_all(s.as_bytes()).unwrap();
    }
}
