// The long record beside the exchange (29.12, three lines of `alpha collect probe` on one machine): how late the last print of a
// coin's ms is heard, on one line and on the first of two or three, by the coin's prints in the 24 ms to it; the lateness common
// to all lines; the requests to the order gate answered inside the late spans. Build: rustc -O long.rs ; run: ./long <dir with
// b/ c/ d/>. The first 3 s of each line are cut.
use std::{collections::{BTreeMap, HashMap}, env, fs, io::{BufRead, BufReader}, path::Path, process::{Command, Stdio}};

/// (coin, trade ms) -> (arrival of its last print, ms; prints of the ms)
type Ms = BTreeMap<(u32, i64), (f64, u32)>;

struct Line {
    ms: Ms,
    /// every coin's trade ms, sorted, one per print
    prints: HashMap<u32, Vec<i64>>,
    first: i64,
    last: i64,
}

fn load(dir: &Path, coins: &mut HashMap<String, u32>) -> Line {
    let mut files: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.to_string_lossy().ends_with(".tsv.zst")).collect();
    files.sort();
    let mut line = Line { ms: Ms::new(), prints: HashMap::new(), first: i64::MAX, last: i64::MIN };
    let mut start: Option<f64> = None;
    for file in files {
        let mut child = Command::new("zstd").arg("-dcq").arg(&file).stdout(Stdio::piped()).spawn().unwrap();
        for row in BufReader::new(child.stdout.take().unwrap()).lines() {
            let row = row.unwrap();
            let f: Vec<&str> = row.split('\t').collect();
            let (Some(Ok(t)), Some(Ok(ns))) = (f.get(1).map(|x| x.parse::<i64>()), f.get(3).map(|x| x.parse::<u64>())) else { continue };
            if f.len() != 4 { continue }
            let a = ns as f64 / 1e6;
            let from = *start.get_or_insert(a);
            if a <= from + 3000.0 { continue }
            let next = coins.len() as u32;
            let c = *coins.entry(f[0].to_string()).or_insert(next);
            let e = line.ms.entry((c, t)).or_insert((a, 0));
            e.0 = e.0.max(a);
            e.1 += 1;
            line.prints.entry(c).or_default().push(t);
            line.first = line.first.min(t);
            line.last = line.last.max(t);
        }
        // a recording stopped while writing ends mid-stream: what decodes is read, and the file is named
        if !child.wait().unwrap().success() {
            println!("cut off at the end, read to there\t{}", file.display());
        }
    }
    for v in line.prints.values_mut() { v.sort_unstable() }
    line
}

/// The coin's prints stamped in the 24 ms to `t`.
fn crowd(line: &Line, c: u32, t: i64) -> usize {
    let v = &line.prints[&c];
    v.partition_point(|&x| x <= t) - v.partition_point(|&x| x < t - 23)
}

/// A sorted sample's quantile, straight between its two neighbours.
fn at(v: &[f64], p: f64) -> f64 {
    let x = (v.len() - 1) as f64 * p;
    let (i, part) = (x as usize, x.fract());
    v[i] + part * (v[(i + 1).min(v.len() - 1)] - v[i])
}

fn row(name: &str, v: &mut [f64]) {
    if v.is_empty() { return println!("{name}\tn 0") }
    v.sort_by(f64::total_cmp);
    println!("{name}\tn {}\thalf {:.2}\t75% {:.2}\t90% {:.2}\t95% {:.2}\t99% {:.2}", v.len(), at(v, 0.5), at(v, 0.75), at(v, 0.9), at(v, 0.95), at(v, 0.99));
}

fn main() {
    let root = env::args().nth(1).expect("usage: long <dir with b/ c/ d/>");
    let mut coins = HashMap::new();
    let lines: Vec<Line> = ["b", "c", "d"].iter().map(|x| load(&Path::new(&root).join(x), &mut coins)).collect();
    let lo = lines.iter().map(|l| l.first).max().unwrap() + 1000;
    let hi = lines.iter().map(|l| l.last).min().unwrap() - 1000;
    // the coin's ms heard on all three with the same prints: (crowd, lateness on each line)
    let common: Vec<((u32, i64), usize, [f64; 3])> = lines[0]
        .ms
        .iter()
        .filter(|((_, t), _)| *t > lo && *t < hi)
        .filter_map(|(&k, &(a, n))| {
            let (b, m) = *lines[1].ms.get(&k)?;
            let (c, o) = *lines[2].ms.get(&k)?;
            let late = [a, b, c].map(|x| x - k.1 as f64);
            (n == m && n == o).then(|| (k, crowd(&lines[0], k.0, k.1), late))
        })
        .collect();
    println!("coin-ms on all three lines with equal prints\t{}\thours {:.2}", common.len(), (hi - lo) as f64 / 3.6e6);
    let first3 = |l: &[f64; 3]| l[0].min(l[1]).min(l[2]);
    let groups: [(&str, usize, usize); 3] = [("all", 0, usize::MAX), ("100-299", 100, 300), ("300+", 300, usize::MAX)];
    for (name, from, to) in groups {
        let here: Vec<&[f64; 3]> = common.iter().filter(|x| x.1 >= from && x.1 < to).map(|x| &x.2).collect();
        let mut one: Vec<f64> = here.iter().flat_map(|l| l.iter().copied()).collect();
        let mut two: Vec<f64> = here.iter().flat_map(|l| [l[0].min(l[1]), l[0].min(l[2]), l[1].min(l[2])]).collect();
        let mut three: Vec<f64> = here.iter().map(|l| first3(l)).collect();
        row(&format!("{name}\tone line"), &mut one);
        row(&format!("{name}\tfirst of two"), &mut two);
        row(&format!("{name}\tfirst of three"), &mut three);
    }
    // the lateness common to the lines, in the crowd; the middle of one line over all coin-ms is the quiet road
    let mut every: Vec<f64> = common.iter().flat_map(|x| x.2.iter().copied()).collect();
    every.sort_by(f64::total_cmp);
    let middle = at(&every, 0.5);
    let big: Vec<&[f64; 3]> = common.iter().filter(|x| x.1 >= 300).map(|x| &x.2).collect();
    let share = |ms: f64| {
        let one = big.iter().flat_map(|l| l.iter()).filter(|&&x| x > ms).count() as f64 / (3 * big.len()) as f64;
        let all = big.iter().filter(|l| first3(l) > ms).count() as f64 / big.len() as f64;
        println!("300+\tover {ms} ms late\tone line {:.1}%\tall three {:.1}%\tcommon {:.0}%", 100.0 * one, 100.0 * all, 100.0 * all / one);
    };
    share(8.0);
    share(16.0);
    let one = big.iter().flat_map(|l| l.iter()).map(|x| x - middle).sum::<f64>() / (3 * big.len()) as f64;
    let all = big.iter().map(|l| first3(l) - middle).sum::<f64>() / big.len() as f64;
    println!("300+\tmean over the middle {middle:.2} ms\tone line {one:.1}\tall three {all:.1}\tcommon {:.0}%", 100.0 * all / one);
    // late spans: from the trade to its first arrival, where all three lines took over 8 ms
    let mut spans: Vec<(f64, f64)> = common.iter().filter(|x| first3(&x.2) > 8.0).map(|x| (x.0 .1 as f64, x.0 .1 as f64 + first3(&x.2))).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut joined: Vec<(f64, f64)> = Vec::new();
    for s in spans {
        match joined.last_mut() {
            Some(last) if s.0 <= last.1 => last.1 = last.1.max(s.1),
            _ => joined.push(s),
        }
    }
    let total: f64 = joined.iter().map(|s| s.1 - s.0).sum();
    let longest = joined.iter().map(|s| s.1 - s.0).fold(0.0, f64::max);
    println!("late spans\t{}\ttotal {:.1} s\tlongest {longest:.0} ms", joined.len(), total / 1000.0);
    let (mut inside, mut outside, mut before) = (Vec::new(), Vec::new(), 0usize);
    for x in ["b", "c", "d"] {
        for l in fs::read_to_string(Path::new(&root).join(x).join("probe.tsv")).unwrap().lines().skip(1) {
            let f: Vec<&str> = l.split('\t').collect();
            // the order gate is the `ws` line; `rest` is the public one
            if f.first() != Some(&"ws") { continue }
            let (Some(Ok(send)), Some(Ok(recv))) = (f.get(5).map(|x| x.parse::<u64>()), f.get(6).map(|x| x.parse::<u64>())) else { continue };
            let (send, recv) = (send as f64 / 1e6, recv as f64 / 1e6);
            if send <= lo as f64 || send >= hi as f64 { continue }
            let i = joined.partition_point(|s| s.0 <= send);
            match i.checked_sub(1).map(|i| joined[i]).filter(|s| send < s.1) {
                Some(s) => {
                    inside.push(recv - send);
                    before += usize::from(recv < s.1);
                }
                None => outside.push(recv - send),
            }
        }
    }
    row("requests sent inside a late span, there and back", &mut inside);
    row("requests outside, there and back", &mut outside);
    println!("answered before the span ended\t{before} of {}", inside.len());
}
