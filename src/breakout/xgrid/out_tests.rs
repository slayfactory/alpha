//! Tests of the output sink (TK-1108) and the throughput micro-benchmark (`#[ignore]`, run on srv).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

use super::*;

fn mix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A reproducible record of a trial id; `range` bounds a month net (a small range makes many ties).
fn synth(trial: u64, range: i32) -> VarOut {
    let mut st = trial ^ 0xABCD_EF01;
    let mut v = VarOut {
        trial,
        ..VarOut::default()
    };
    for x in &mut v.net {
        *x = (mix(&mut st) % (2 * range as u64 + 1)) as i32 - range;
    }
    v.stops_n = (mix(&mut st) % 50) as u32;
    v.stops_sum = -((mix(&mut st) % 100_000) as i64);
    v.small_n = (mix(&mut st) % 90) as u32;
    v.small_sum = -((mix(&mut st) % 20_000) as i64);
    v.wins_n = (mix(&mut st) % 200) as u32;
    v.wins_sum = (mix(&mut st) % 300_000) as i64;
    v.cells = 1 + mix(&mut st) % 5;
    v.ntr = (mix(&mut st) % 400) as u32;
    v.unres = (mix(&mut st) % 3) as u32;
    v.fill_month_stats();
    v
}

fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("xgrid-out-test-{}-{name}", std::process::id()))
}

fn brute<K: Fn(&VarOut) -> i64>(recs: &[VarOut], key: K, k: usize) -> Vec<Top> {
    let mut all: Vec<Top> = recs
        .iter()
        .map(|r| Top {
            key: key(r),
            rec: *r,
        })
        .collect();
    all.sort_unstable_by(best_first);
    all.truncate(k);
    all
}

fn spec3() -> GridSpec {
    let k = |name: &str, n: usize| GridKey {
        name: name.into(),
        values: (0..n).map(|i| format!("{name}{i}")).collect(),
    };
    GridSpec {
        keys: vec![k("a", 5), k("b", 7), k("c", 11)],
    }
}

#[test]
fn record_bytes_roundtrip() {
    let v = synth(123_456_789_012, 50_000);
    let b = v.to_le();
    assert_eq!(b.len(), REC_BYTES);
    assert_eq!(VarOut::from_le(&b), v);
    assert_eq!(v.below0 as usize, v.net.iter().filter(|&&x| x < 0).count());
    assert_eq!(v.worst, *v.net.iter().min().unwrap());
    assert_eq!(payload_bytes_per_variant(), 4 * NM + 3 * 12 + 4 + 1 + 16);
    assert_eq!(REC_BYTES, 8 + payload_bytes_per_variant());
}

#[test]
fn fixed_point_conversion() {
    assert_eq!(fx(12.34), 123_400);
    assert_eq!(fx(-0.01), -100);
    assert_eq!(fx(0.0), 0);
    assert_eq!(fx(0.00004), 0, "below half a unit");
    assert_eq!(fx(0.00006), 1, "above half a unit rounds away from zero");
    assert_eq!(fx(-0.00006), -1);
    assert_eq!(fx64(-123_456.789_01), -1_234_567_890);
    assert_eq!(10_i64.pow(DECIMALS as u32), FX_SCALE);
}

#[test]
fn record_from_the_f64_walk_record() {
    let mut net = [0.0f64; NM];
    net[0] = 1.5;
    net[3] = -2.25;
    net[16] = 0.0001;
    let v = VarOut::from_f64(42, &net, [3, 7, 11], [-4.5, -0.75, 9.0], 21, 2, 6);
    assert_eq!((v.trial, v.cells, v.ntr, v.unres), (42, 6, 21, 2));
    assert_eq!((v.net[0], v.net[3], v.net[16]), (15_000, -22_500, 1));
    assert_eq!((v.stops_n, v.small_n, v.wins_n), (3, 7, 11));
    assert_eq!(
        (v.stops_sum, v.small_sum, v.wins_sum),
        (-45_000, -7_500, 90_000)
    );
    assert_eq!((v.worst, v.below0), (-22_500, 1));
}

#[test]
#[should_panic(expected = "does not fit")]
fn fixed_point_refuses_a_huge_value() {
    let _ = fx(1e12);
}

#[test]
#[should_panic(expected = "does not fit")]
fn fixed_point_refuses_nan() {
    let _ = fx(f64::NAN);
}

#[test]
fn grid_spec_mixed_radix() {
    let s = spec3();
    assert_eq!(s.n_trials().unwrap(), 5 * 7 * 11);
    assert_eq!(s.decode(0), vec![0, 0, 0]);
    assert_eq!(s.decode(1), vec![0, 0, 1], "the last key is the fastest");
    assert_eq!(s.decode(11), vec![0, 1, 0]);
    assert_eq!(s.decode(77), vec![1, 0, 0]);
    for t in 0..385 {
        assert_eq!(s.encode(&s.decode(t)), t);
    }
    assert_eq!(s.describe(78), vec![("a", "a1"), ("b", "b0"), ("c", "c1")]);
}

#[test]
fn grid_spec_refuses_overflow_and_empty() {
    let two = GridKey {
        name: "k".into(),
        values: vec!["0".into(), "1".into()],
    };
    let s = GridSpec {
        keys: vec![two.clone(); 64],
    };
    assert!(s.n_trials().is_err(), "2^64 variants overflow u64");
    let s = GridSpec {
        keys: vec![two.clone(); 63],
    };
    assert_eq!(s.n_trials().unwrap(), 1 << 63);
    let s = GridSpec {
        keys: vec![GridKey {
            name: "e".into(),
            values: vec![],
        }],
    };
    assert!(s.n_trials().is_err());
}

fn run_top<K: Fn(&VarOut) -> i64 + Sync>(
    recs: &[VarOut],
    key: K,
    k: usize,
    threads: usize,
    chunk: u64,
) -> Out {
    let sink = Sink::new(key, k, None);
    sink.run(threads, recs.len() as u64, chunk, |lo, hi, h| {
        for r in &recs[lo as usize..hi as usize] {
            h.push(r);
        }
    });
    sink.finish().unwrap()
}

fn same(a: &[Top], b: &[Top]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert_eq!((x.key, x.rec.trial), (y.key, y.rec.trial));
        assert_eq!(x.rec, y.rec);
    }
}

#[test]
fn top_k_equals_a_full_sort_for_each_key() {
    let recs: Vec<VarOut> = (0..6000).map(|t| synth(t, 40)).collect();
    for k in [1usize, 7, 100, 1000] {
        same(
            &run_top(&recs, key_total, k, 1, 777).top,
            &brute(&recs, key_total, k),
        );
        same(
            &run_top(&recs, key_worst, k, 1, 777).top,
            &brute(&recs, key_worst, k),
        );
        same(
            &run_top(&recs, key_months_then_total, k, 1, 777).top,
            &brute(&recs, key_months_then_total, k),
        );
        let km = key_month(3);
        same(&run_top(&recs, km, k, 1, 777).top, &brute(&recs, km, k));
    }
}

#[test]
fn top_k_with_many_ties_is_the_same_for_any_thread_count_and_chunk() {
    let recs: Vec<VarOut> = (0..20_000).map(|t| synth(t, 1)).collect();
    let key = |v: &VarOut| i64::from(v.worst) + i64::from(v.below0 % 3);
    let want = brute(&recs, key, 50);
    for (threads, chunk) in [(1, 20_000), (3, 97), (8, 13), (5, 1)] {
        let out = run_top(&recs, key, 50, threads, chunk);
        same(&out.top, &want);
        assert_eq!(out.stats.seen, 20_000);
    }
}

#[test]
fn keys_only_top_k_has_the_same_keys_and_trials() {
    let recs: Vec<VarOut> = (0..8000).map(|t| synth(t, 3)).collect();
    let key = |v: &VarOut| i64::from(v.worst) + i64::from(v.below0 % 5);
    let want = brute(&recs, key, 64);
    let sink = Sink::keys_only(key, 64, None);
    sink.run(4, 8000, 211, |lo, hi, h| {
        for r in &recs[lo as usize..hi as usize] {
            h.push(r);
        }
    });
    let out = sink.finish().unwrap();
    assert_eq!(out.top.len(), 64);
    for (g, w) in out.top.iter().zip(&want) {
        assert_eq!((g.key, g.rec.trial), (w.key, w.rec.trial));
        assert_eq!(
            g.rec,
            VarOut {
                trial: w.rec.trial,
                ..VarOut::default()
            }
        );
    }
}

#[test]
fn top_k_with_a_handle_per_chunk() {
    // many short-lived handles: the pool is pruned at 2K and the shared reject key rises
    let recs: Vec<VarOut> = (0..5000).map(|t| synth(t, 30)).collect();
    let sink = Sink::new(key_total, 10, None);
    std::thread::scope(|s| {
        for part in recs.chunks(13) {
            let sink = &sink;
            s.spawn(move || {
                let mut h = sink.handle();
                for r in part {
                    h.push(r);
                }
            });
        }
    });
    let out = sink.finish().unwrap();
    same(&out.top, &brute(&recs, key_total, 10));
    assert_eq!(out.stats.handles, 5000u64.div_ceil(13));
}

#[test]
fn top_k_larger_than_the_input_returns_everything_sorted() {
    let recs: Vec<VarOut> = (0..300).map(|t| synth(t, 40)).collect();
    let out = run_top(&recs, key_total, 1_000_000, 4, 50);
    same(&out.top, &brute(&recs, key_total, 1_000_000));
    assert_eq!(out.top.len(), 300);
}

#[test]
fn top_k_zero_keeps_nothing_and_counts() {
    let recs: Vec<VarOut> = (0..500).map(|t| synth(t, 40)).collect();
    let out = run_top(&recs, key_total, 0, 2, 64);
    assert!(out.top.is_empty());
    assert_eq!(out.stats.seen, 500);
    assert_eq!(out.stats.cells, recs.iter().map(|r| r.cells).sum::<u64>());
    assert!(out.stats.rec_per_s > 0.0);
}

#[test]
fn top_k_when_every_record_enters() {
    // ascending key: each new record beats the K-th, the buffer prunes every K records
    let recs: Vec<VarOut> = (0..9000).map(|t| synth(t, 5)).collect();
    let out = run_top(&recs, |v| v.trial as i64, 100, 3, 211);
    let want: Vec<u64> = (8900..9000).rev().collect();
    let got: Vec<u64> = out.top.iter().map(|t| t.rec.trial).collect();
    assert_eq!(got, want);
}

#[test]
fn hot_path_does_not_allocate_after_warm_up() {
    let recs: Vec<VarOut> = (0..40_000).map(|t| synth(t, 40)).collect();
    let sink = Sink::new(key_total, 100, None);
    let mut h = sink.handle();
    for r in &recs[..20_000] {
        h.push(r);
    }
    let (_, c) = crate::alloc_count::measure(|| {
        for r in &recs[20_000..] {
            h.push(r);
        }
    });
    assert_eq!(c.allocations, 0, "allocations after warm-up: {c:?}");
    drop(h);
    same(&sink.finish().unwrap().top, &brute(&recs, key_total, 100));
}

fn dump_run(path: &std::path::Path, spec: &GridSpec, only: Option<u64>, threads: usize) -> Out {
    let n = spec.n_trials().unwrap();
    let dump = Dump::create(path, spec, "test table").unwrap();
    let sink = Sink::new(key_total, 5, Some(dump));
    sink.run(threads, only.unwrap_or(n), 17, |lo, hi, h| {
        for t in lo..hi {
            h.push(&synth(t, 1000));
        }
    });
    sink.finish().unwrap()
}

#[test]
fn dump_reads_back_every_trial_and_the_grid() {
    let path = tmp("full.xgo");
    let spec = spec3();
    let out = dump_run(&path, &spec, None, 4);
    let info = out.dump.unwrap();
    assert!(info.complete);
    assert_eq!((info.n_trials, info.n_written), (385, 385));
    assert_eq!(info.bytes, std::fs::metadata(&path).unwrap().len());
    let r = DumpReader::open(&path).unwrap();
    assert!(r.complete());
    assert_eq!(r.n_written(), 385);
    assert_eq!(r.spec(), &spec);
    assert_eq!(r.note(), "test table");
    for t in 0..385 {
        assert_eq!(r.get(t), synth(t, 1000), "trial {t}");
        assert!(r.is_written(t));
    }
    assert_eq!(r.spec().describe(300), spec.describe(300));
    // a month column is n little-endian i32
    let c = r.net_col(4);
    assert_eq!(c.len(), 385 * 4);
    assert_eq!(
        i32::from_le_bytes(c[8..12].try_into().unwrap()),
        synth(2, 1000).net[4]
    );
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn dump_with_scattered_arrival_across_blocks() {
    // 3000 trials (a short last block), arriving in a stride order from two threads: runs of one slot, blocks
    // shared between handles, a handle returning to a block it left
    let path = tmp("scatter.xgo");
    let spec = GridSpec {
        keys: vec![
            GridKey {
                name: "x".into(),
                values: (0..3).map(|i| i.to_string()).collect(),
            },
            GridKey {
                name: "y".into(),
                values: (0..1000).map(|i| i.to_string()).collect(),
            },
        ],
    };
    let dump = Dump::create(&path, &spec, "scatter").unwrap();
    let sink = Sink::new(key_total, 3, Some(dump));
    sink.run(2, 3000, 1500, |lo, hi, h| {
        for i in lo..hi {
            h.push(&synth((i * 7) % 3000, 900));
        }
    });
    let out = sink.finish().unwrap();
    assert!(out.dump.unwrap().complete);
    let r = DumpReader::open(&path).unwrap();
    assert!(r.complete());
    for t in 0..3000 {
        assert_eq!(r.get(t), synth(t, 900), "trial {t}");
    }
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn dump_prefault_leaves_header_and_data_intact() {
    let path = tmp("prefault.xgo");
    let spec = spec3();
    let dump = Dump::create(&path, &spec, "prefault").unwrap();
    let secs = dump.prefault(3).unwrap();
    assert!(secs >= 0.0);
    let sink = Sink::new(key_total, 5, Some(dump));
    sink.run(2, 385, 50, |lo, hi, h| {
        for t in lo..hi {
            h.push(&synth(t, 700));
        }
    });
    assert!(sink.finish().unwrap().dump.unwrap().complete);
    let r = DumpReader::open(&path).unwrap();
    assert_eq!(r.note(), "prefault");
    for t in 0..385 {
        assert_eq!(r.get(t), synth(t, 700));
    }
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn in_memory_dump_reads_in_place_and_saves_to_a_file() {
    let spec = spec3();
    let d = Dump::in_memory(&spec, "mem").unwrap();
    let sink = Sink::new(key_total, 2, Some(d));
    sink.run(3, 385, 50, |lo, hi, h| {
        for t in lo..hi {
            h.push(&synth(t, 500));
        }
    });
    let mut out = sink.finish().unwrap();
    let info = out.dump.take().unwrap();
    assert!(info.complete && info.path.is_none());
    assert_eq!(info.n_written, 385);
    let d = out.dump_data.take().unwrap();
    let path = tmp("saved.xgo");
    assert_eq!(d.save(&path).unwrap(), info.bytes);
    let from_file = DumpReader::open(&path).unwrap();
    let in_place = d.into_reader().unwrap();
    assert!(in_place.complete() && from_file.complete());
    assert_eq!(in_place.spec(), &spec);
    assert_eq!(from_file.spec(), &spec);
    for t in 0..385 {
        assert_eq!(in_place.get(t), synth(t, 500), "trial {t}");
        assert_eq!(from_file.get(t), in_place.get(t));
    }
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn dump_with_a_missing_trial_is_incomplete() {
    let path = tmp("part.xgo");
    let spec = spec3();
    let out = dump_run(&path, &spec, Some(200), 2);
    let info = out.dump.unwrap();
    assert!(!info.complete);
    assert_eq!(info.n_written, 200);
    let r = DumpReader::open(&path).unwrap();
    assert!(!r.complete());
    assert!(r.is_written(199) && !r.is_written(200));
    std::fs::remove_file(&path).unwrap();
}

#[test]
#[should_panic(expected = "pushed twice")]
fn dump_refuses_a_trial_pushed_twice() {
    let path = tmp("dup.xgo");
    let dump = Dump::create(&path, &spec3(), "").unwrap();
    let sink = Sink::new(key_total, 1, Some(dump));
    let mut h = sink.handle();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.push(&synth(5, 10));
        h.push(&synth(6, 10));
        h.push(&synth(5, 10));
    }));
    let _ = std::fs::remove_file(&path);
    if let Err(e) = r {
        std::panic::resume_unwind(e);
    }
}

#[test]
#[should_panic(expected = "outside 0..")]
fn dump_refuses_a_trial_outside_the_grid() {
    let path = tmp("range.xgo");
    let dump = Dump::create(&path, &spec3(), "").unwrap();
    let sink = Sink::new(key_total, 1, Some(dump));
    let mut h = sink.handle();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.push(&synth(385, 10))));
    let _ = std::fs::remove_file(&path);
    if let Err(e) = r {
        std::panic::resume_unwind(e);
    }
}

#[test]
fn dump_reader_refuses_a_foreign_or_cut_file() {
    let junk = tmp("junk.xgo");
    std::fs::write(&junk, vec![7u8; 8192]).unwrap();
    assert!(DumpReader::open(&junk).is_err());
    std::fs::remove_file(&junk).unwrap();
    let path = tmp("cut.xgo");
    let _ = dump_run(&path, &spec3(), None, 1);
    let len = std::fs::metadata(&path).unwrap().len();
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(len - 4096 * 3)
        .unwrap();
    assert!(
        DumpReader::open(&path).is_err(),
        "a truncated dump is refused"
    );
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn top_file_is_fixed_size_records() {
    let recs: Vec<VarOut> = (0..400).map(|t| synth(t, 40)).collect();
    let out = run_top(&recs, key_total, 25, 2, 64);
    let path = tmp("top.bin");
    let bytes = write_top_bin(&path, &out.top).unwrap();
    assert_eq!(bytes, 25 * REC_BYTES as u64);
    let back = read_top_bin(&path).unwrap();
    assert_eq!(back.len(), 25);
    for (b, t) in back.iter().zip(&out.top) {
        assert_eq!(*b, t.rec);
    }
    std::fs::remove_file(&path).unwrap();
}

// ---------------------------------------------------------------------------------------------------------------------
// Throughput micro-benchmark: `XG_BENCH_N` records (default 1e8) through the sink on `XG_BENCH_THREADS` threads.
// Run on srv: the test binary with `--ignored out_bench --nocapture` under `systemd-run` (see the card).
// Cases: the generator alone; the sink alone (a per-thread block of records is replayed with a fresh trial id and
// one fresh net, so the generator costs next to nothing); the sink with the full dump (page-faults counted apart
// and together); a key that rises with the trial id (every record enters the buffer); generator + sink.

/// A cheap synthetic record: one hash per two month nets.
#[inline]
fn synth_fast(trial: u64) -> VarOut {
    let mut v = VarOut {
        trial,
        ..VarOut::default()
    };
    let mut st = trial.wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ 0x5851_F42D_4C95_7F2D;
    for pair in v.net.chunks_mut(2) {
        let h = mix(&mut st);
        pair[0] = ((h & 0x3_FFFF) as i32) - 0x1_E000; // -123k..+139k units: about -12..+14 % of a stake
        if let Some(b) = pair.get_mut(1) {
            *b = (((h >> 32) & 0x3_FFFF) as i32) - 0x1_E000;
        }
    }
    let h = mix(&mut st);
    v.stops_n = (h & 63) as u32;
    v.stops_sum = -(((h >> 8) & 0xF_FFFF) as i64);
    v.small_n = ((h >> 28) & 127) as u32;
    v.small_sum = -(((h >> 36) & 0x7_FFFF) as i64);
    v.wins_n = ((h >> 50) & 255) as u32;
    v.wins_sum = ((h >> 20) & 0x3F_FFFF) as i64;
    v.cells = 1 + (h >> 58);
    v.ntr = ((h >> 40) & 511) as u32;
    v.unres = ((h >> 52) & 3) as u32;
    v.fill_month_stats();
    v
}

const BLOCK: usize = 512;

/// The replayed record of a trial: a block entry with the trial id and the first month net renewed.
#[inline]
fn replay(block: &mut [VarOut], t: u64) -> &VarOut {
    let r = &mut block[(t as usize) & (BLOCK - 1)];
    r.trial = t;
    r.net[0] = ((t.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 46) as i32) - 0x1_E000;
    r
}

fn env_u64(name: &str, dflt: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.replace('_', "").parse().ok())
        .unwrap_or(dflt)
}

fn bench_grid(n: u64) -> GridSpec {
    // n = a * 100^3; `n` is a multiple of 1e6
    let k = |name: &str, c: u64| GridKey {
        name: name.into(),
        values: (0..c).map(|i| i.to_string()).collect(),
    };
    GridSpec {
        keys: vec![
            k("a", (n / 1_000_000).max(1)),
            k("b", 100),
            k("c", 100),
            k("d", 100),
        ],
    }
}

/// Where the dump of a case goes.
enum Dk {
    None,
    /// A file in the directory; prefault it first or not.
    File(PathBuf, bool),
    /// Anonymous memory; prefault it first or not.
    Mem(bool),
}

struct Bench {
    threads: usize,
    n: u64,
    chunk: u64,
    lines: Vec<String>,
}

impl Bench {
    fn run<K: Fn(&VarOut) -> i64 + Sync>(
        &mut self,
        name: &str,
        key: K,
        k: usize,
        dk: &Dk,
        gen: bool,
    ) -> Out {
        let (n, chunk, threads) = (self.n, self.chunk, self.threads);
        let mut pre = String::new();
        let t = Instant::now();
        let dump = match dk {
            Dk::None => None,
            Dk::File(dir, prefault) => {
                let path = dir.join(format!("xgrid-out-bench-{}.xgo", std::process::id()));
                let d = Dump::create(&path, &bench_grid(n), "synthetic benchmark").unwrap();
                let create = t.elapsed().as_secs_f64();
                let pf = if *prefault {
                    d.prefault(threads).unwrap()
                } else {
                    0.0
                };
                pre = format!(
                    "; create {create:.3} s, prefault {pf:.3} s, both outside the push span"
                );
                Some(d)
            }
            Dk::Mem(prefault) => {
                let d = Dump::in_memory(&bench_grid(n), "synthetic benchmark").unwrap();
                let create = t.elapsed().as_secs_f64();
                let pf = if *prefault {
                    d.prefault(threads).unwrap()
                } else {
                    0.0
                };
                pre = format!(
                    "; create {create:.3} s, prefault {pf:.3} s, both outside the push span"
                );
                Some(d)
            }
        };
        let sink = Sink::new(key, k, dump);
        let t0 = Instant::now();
        sink.run(threads, n, chunk, |lo, hi, h| {
            if gen {
                for t in lo..hi {
                    h.push(&synth_fast(t));
                }
            } else {
                let mut block: Vec<VarOut> = (0..BLOCK as u64).map(synth_fast).collect();
                for t in lo..hi {
                    h.push(replay(&mut block, t));
                }
            }
        });
        let push_s = t0.elapsed().as_secs_f64();
        let out = sink.finish().unwrap();
        self.lines.push(format!(
            "{name}: {n} records in {push_s:.3} s = {:.3e} records a second ({:.1} ns a record on {threads} threads){pre}",
            n as f64 / push_s,
            push_s * threads as f64 * 1e9 / n as f64
        ));
        if let Some(d) = &out.dump {
            self.lines.push(format!(
                "  dump {} bytes = {:.3} bytes a variant ({} payload + bitmap and header); complete {}, written {}",
                d.bytes,
                d.bytes as f64 / n as f64,
                d.payload_bytes_per_variant,
                d.complete,
                d.n_written
            ));
        }
        out
    }
}

/// The sink alone (replayed records) with keys-only candidates.
fn keys_only_case<K: Fn(&VarOut) -> i64 + Sync>(
    b: &mut Bench,
    name: &str,
    key: K,
    k: usize,
) -> Out {
    let (n, chunk, threads) = (b.n, b.chunk, b.threads);
    let sink = Sink::keys_only(key, k, None);
    let t0 = Instant::now();
    sink.run(threads, n, chunk, |lo, hi, h| {
        let mut block: Vec<VarOut> = (0..BLOCK as u64).map(synth_fast).collect();
        for t in lo..hi {
            h.push(replay(&mut block, t));
        }
    });
    let push_s = t0.elapsed().as_secs_f64();
    let out = sink.finish().unwrap();
    b.lines.push(format!(
        "{name}: {n} records in {push_s:.3} s = {:.3e} records a second ({:.1} ns a record on {threads} threads)",
        n as f64 / push_s,
        push_s * threads as f64 * 1e9 / n as f64
    ));
    out
}

#[test]
#[ignore]
fn out_bench() {
    let threads = env_u64(
        "XG_BENCH_THREADS",
        std::thread::available_parallelism().map_or(1, |x| x.get() as u64),
    ) as usize;
    let n = env_u64("XG_BENCH_N", 100_000_000) / 1_000_000 * 1_000_000;
    let k = env_u64("XG_BENCH_K", 100_000) as usize;
    let dir = PathBuf::from(std::env::var("XG_BENCH_DIR").unwrap_or_else(|_| "/dev/shm".into()));
    let mut b = Bench {
        threads,
        n,
        chunk: 1 << 16,
        lines: Vec::new(),
    };
    b.lines.push(format!(
        "threads {threads}, records {n}, top-K {k}, chunk {}, record {REC_BYTES} bytes, dump dir {}",
        b.chunk,
        dir.display()
    ));

    // generator alone (the sink is bypassed)
    let next = AtomicU64::new(0);
    let sum = AtomicU64::new(0);
    let t0 = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut acc = 0i64;
                loop {
                    let lo = next.fetch_add(b.chunk, Relaxed);
                    if lo >= n {
                        break;
                    }
                    for t in lo..(lo + b.chunk).min(n) {
                        acc = acc.wrapping_add(key_total(&std::hint::black_box(synth_fast(t))));
                    }
                }
                sum.fetch_add(acc as u64, Relaxed);
            });
        }
    });
    let secs = t0.elapsed().as_secs_f64();
    b.lines.push(format!(
        "generator alone: {n} records in {secs:.3} s = {:.3e} records a second ({:.1} ns a record on {threads} threads), checksum {}",
        n as f64 / secs,
        secs * threads as f64 * 1e9 / n as f64,
        sum.load(Relaxed)
    ));

    let top_only = b.run(
        "sink alone, top-K, random keys",
        key_total,
        k,
        &Dk::None,
        false,
    );
    b.lines.push(format!(
        "  top-K first key {:?}, last key {:?}; handles {}",
        top_only.top.first().map(|t| t.key),
        top_only.top.last().map(|t| t.key),
        top_only.stats.handles
    ));
    let keys_random = keys_only_case(
        &mut b,
        "sink alone, keys-only top-K, random keys",
        key_total,
        k,
    );
    let rising_keys = keys_only_case(
        &mut b,
        "sink alone, keys-only top-K, rising key",
        |v: &VarOut| v.trial as i64,
        k,
    );
    let _ = (keys_random, rising_keys);
    let no_top = b.run(
        "sink alone, counters only (K = 0)",
        key_total,
        0,
        &Dk::None,
        false,
    );
    let _ = no_top;
    let rising = b.run(
        "sink alone, top-K, key rising with the trial id (every record enters)",
        |v: &VarOut| v.trial as i64,
        k,
        &Dk::None,
        false,
    );
    let _ = rising;
    let mut cold = b.run(
        "sink + full dump in a file, no prefault",
        key_total,
        k,
        &Dk::File(dir.clone(), false),
        false,
    );
    let ok_cold = spot_and_clean(&mut cold, n);
    let mut pre = b.run(
        "sink + full dump in a file, prefaulted",
        key_total,
        k,
        &Dk::File(dir.clone(), true),
        false,
    );
    let ok_pre = spot_and_clean(&mut pre, n);
    let mut mem = b.run(
        "sink + full dump in anonymous memory",
        key_total,
        k,
        &Dk::Mem(false),
        false,
    );
    let complete = mem.dump.as_ref().unwrap().complete;
    let ok_mem = spot_and_clean(&mut mem, n);
    let same_top = |a: &Out, c: &Out| {
        a.top.len() == c.top.len()
            && a.top
                .iter()
                .zip(&c.top)
                .all(|(x, y)| x.key == y.key && x.rec.trial == y.rec.trial)
    };
    b.lines.push(format!(
        "  checks: dump spot check of 5 trials, file cold {ok_cold}, file prefaulted {ok_pre}, memory {ok_mem}; top-K identical with and without the dump {}",
        same_top(&top_only, &cold) && same_top(&top_only, &pre) && same_top(&top_only, &mem)
    ));
    let _ = b.run("generator + sink, top-K", key_total, k, &Dk::None, true);
    let mut g1 = b.run(
        "generator + sink + full dump in a file, prefaulted",
        key_total,
        k,
        &Dk::File(dir.clone(), true),
        true,
    );
    let _ = spot_and_clean(&mut g1, n);
    let mut g2 = b.run(
        "generator + sink + full dump in anonymous memory",
        key_total,
        k,
        &Dk::Mem(false),
        true,
    );
    let _ = spot_and_clean(&mut g2, n);
    // saving an in-memory dump to a file: one sequential pass
    let mut m3 = b.run(
        "sink + full dump in anonymous memory (for the save below)",
        key_total,
        k,
        &Dk::Mem(false),
        false,
    );
    let d3 = m3.dump_data.take().unwrap();
    let path = dir.join(format!("xgrid-out-bench-save-{}.xgo", std::process::id()));
    let t = Instant::now();
    let bytes = d3.save(&path).unwrap();
    let save_s = t.elapsed().as_secs_f64();
    b.lines.push(format!(
        "  save of the in-memory dump to {}: {bytes} bytes in {save_s:.3} s = {:.2} GB a second",
        dir.display(),
        bytes as f64 / save_s / 1e9
    ));
    drop(d3);
    let ok_save = DumpReader::open(&path).unwrap().complete();
    let _ = std::fs::remove_file(&path);
    b.lines
        .push(format!("  the saved file opens and is complete: {ok_save}"));

    let text = b.lines.join("\n");
    println!("{text}");
    if let Ok(p) = std::env::var("XG_BENCH_OUT") {
        std::fs::write(p, &text).unwrap();
    }
    assert!(ok_cold && ok_pre && ok_mem && ok_save && complete);
}

/// The dump cases alone, repeated: `XG_BENCH_REPS` rounds (default 3) of a file prefaulted, memory cold, memory prefaulted.
#[test]
#[ignore]
fn out_bench_dump() {
    let threads = env_u64(
        "XG_BENCH_THREADS",
        std::thread::available_parallelism().map_or(1, |x| x.get() as u64),
    ) as usize;
    let n = env_u64("XG_BENCH_N", 100_000_000) / 1_000_000 * 1_000_000;
    let k = env_u64("XG_BENCH_K", 100_000) as usize;
    let reps = env_u64("XG_BENCH_REPS", 3);
    let dir = PathBuf::from(std::env::var("XG_BENCH_DIR").unwrap_or_else(|_| "/dev/shm".into()));
    let mut b = Bench {
        threads,
        n,
        chunk: 1 << 16,
        lines: Vec::new(),
    };
    b.lines.push(format!(
        "dump cases: threads {threads}, records {n}, top-K {k}, rounds {reps}, dump dir {}",
        dir.display()
    ));
    for round in 1..=reps {
        b.lines.push(format!(
            "round {round}, load {}",
            std::fs::read_to_string("/proc/loadavg")
                .unwrap_or_default()
                .trim()
        ));
        for (name, dk) in [
            ("file prefaulted", Dk::File(dir.clone(), true)),
            ("memory cold", Dk::Mem(false)),
            ("memory prefaulted", Dk::Mem(true)),
        ] {
            let mut o = b.run(
                &format!("sink + full dump, {name}"),
                key_total,
                k,
                &dk,
                false,
            );
            assert!(spot_and_clean(&mut o, n));
        }
    }
    let text = b.lines.join("\n");
    println!("{text}");
    if let Ok(p) = std::env::var("XG_BENCH_OUT") {
        std::fs::write(p, &text).unwrap();
    }
}

/// Spot-checks 5 trials of a finished replay dump against the generator and removes the file.
fn spot_and_clean(out: &mut Out, n: u64) -> bool {
    let data = out.dump_data.take().unwrap();
    let path = out.dump.as_ref().and_then(|d| d.path.clone());
    let r = match &path {
        Some(p) => {
            drop(data);
            DumpReader::open(p).unwrap()
        }
        None => data.into_reader().unwrap(),
    };
    let ok = [0, 1, n / 3, n / 2 + 7, n - 1].iter().all(|&t| {
        let (g, w) = (r.get(t), replay_ref(t));
        g.trial == t
            && g.net[1..] == w.net[1..]
            && g.wins_sum == w.wins_sum
            && g.stops_n == w.stops_n
    });
    drop(r);
    if let Some(p) = path {
        let _ = std::fs::remove_file(p);
    }
    ok
}

/// What the replay of trial `t` wrote into a block entry, for the spot check (months 1.. come from the block).
fn replay_ref(t: u64) -> VarOut {
    synth_fast(t & (BLOCK as u64 - 1))
}
