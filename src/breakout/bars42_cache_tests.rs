//! TK-1115 part M: the minute-bar cache gives the columns and funding rows of the plain read, cold and warm; a changed chunk can not hit; a damaged file is refused.
use super::bars42::{encode_day, full_bytes, read_b42, ref_bytes, store_bytes, RefHead};
use super::bars42_cache::BarsCache;
use super::bars42_tests::day;
use super::data::{t0_ms, MIN_MS, N_MIN};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;

const DAY_MS: i64 = 86_400_000;

/// Window days 0..=7 (the last one cut at 12:00, `end_ms`), a day before the grid, a day after the data end and a hole (grid day 3 is not in the store).
struct Fix {
    _tmp: tempfile::TempDir,
    store: PathBuf,
    rf: PathBuf,
    head: RefHead,
    cache_dir: PathBuf,
}

fn store_of(seed: i64) -> Vec<u8> {
    let t0_day = (t0_ms() / DAY_MS) as i32;
    let mut days: Vec<(i32, Vec<u8>)> = vec![(t0_day - 1, encode_day(&day(99), 3).expect("enc"))];
    for gd in 0..10i32 {
        if gd == 3 {
            continue;
        }
        days.push((
            t0_day + gd,
            encode_day(&day(i64::from(gd) + seed), 3).expect("enc"),
        ));
    }
    let t0_min = t0_ms() / MIN_MS;
    let fund: Vec<(i64, i64, i64)> = (0..30)
        .map(|k| (t0_min - 480 + k * 480, 10_000 + k, 5_000_000_000 + k))
        .collect();
    store_bytes(&days, &fund)
}

fn fix() -> Fix {
    let tmp = tempfile::tempdir().expect("tmp");
    let store = tmp.path().join("AAA.m42");
    std::fs::write(&store, store_of(7)).expect("store");
    let head = RefHead {
        t0_ms: t0_ms(),
        end_ms: t0_ms() + 7 * DAY_MS + DAY_MS / 2,
        fund_last_min: t0_ms() / MIN_MS + 480 * 20,
        store: store.clone(),
    };
    let rf = tmp.path().join("AAA.b42");
    std::fs::write(&rf, ref_bytes(N_MIN, &head)).expect("ref");
    let cache_dir = tmp.path().join("cache");
    Fix {
        _tmp: tmp,
        store,
        rf,
        head,
        cache_dir,
    }
}

/// The plain read (the cache is off in the test process): what the cached read must give.
fn plain(f: &Fix) -> Vec<u8> {
    let (n, c, fu) = read_b42(&f.rf).expect("plain");
    full_bytes(n, &c, &fu)
}

fn cached(cache: &BarsCache, f: &Fix) -> Vec<u8> {
    let (n, c, fu) = cache.read_window(&f.head, N_MIN).expect("cached");
    full_bytes(n, &c, &fu)
}

fn new_cache(f: &Fix, cap_bytes: u64) -> BarsCache {
    BarsCache::new(f.cache_dir.clone(), cap_bytes, 0)
}

fn bd_files(dir: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "bd") {
                v.push(p);
            }
        }
    }
    v.sort();
    v
}

fn c(a: &std::sync::atomic::AtomicU64) -> u64 {
    a.load(Relaxed)
}

#[test]
fn cold_and_warm_equal_the_plain_read() {
    let f = fix();
    let want = plain(&f);
    let cache = new_cache(&f, 1 << 30);
    assert_eq!(cached(&cache, &f), want, "cold");
    // window days 0..=7 minus the hole (3) = 7 days in the store
    assert_eq!(
        (
            c(&cache.counters.absent),
            c(&cache.counters.written),
            c(&cache.counters.hit)
        ),
        (7, 7, 0)
    );
    assert_eq!(bd_files(&f.cache_dir).len(), 7);
    assert_eq!(cached(&cache, &f), want, "warm");
    assert_eq!((c(&cache.counters.hit), c(&cache.counters.written)), (7, 7));
    // a new process (another cache object over the same directory) hits as well; a touched store with the same bytes too
    let again = new_cache(&f, 1 << 30);
    std::fs::write(&f.store, store_of(7)).expect("rewrite same bytes");
    assert_eq!(cached(&again, &f), want, "new object");
    assert_eq!((c(&again.counters.hit), c(&again.counters.written)), (7, 0));
}

#[test]
fn a_changed_chunk_never_hits() {
    let f = fix();
    let cache = new_cache(&f, 1 << 30);
    cached(&cache, &f);
    // another content for every day (seed 8): all window days must be refused, the answer is the new store's
    std::fs::write(&f.store, store_of(8)).expect("store 2");
    let want = plain(&f);
    assert_eq!(cached(&cache, &f), want, "after the change");
    assert_eq!((c(&cache.counters.stale), c(&cache.counters.hit)), (7, 0));
    // one day changed: the others hit, the changed one is refused and rewritten
    let t0_day = (t0_ms() / DAY_MS) as i32;
    let mut days: Vec<(i32, Vec<u8>)> = vec![(t0_day - 1, encode_day(&day(99), 3).expect("enc"))];
    for gd in 0..10i32 {
        if gd == 3 {
            continue;
        }
        let seed = if gd == 5 { 500 } else { i64::from(gd) + 8 };
        days.push((t0_day + gd, encode_day(&day(seed), 3).expect("enc")));
    }
    let t0_min = t0_ms() / MIN_MS;
    let fund: Vec<(i64, i64, i64)> = (0..30)
        .map(|k| (t0_min - 480 + k * 480, 10_000 + k, 5_000_000_000 + k))
        .collect();
    std::fs::write(&f.store, store_bytes(&days, &fund)).expect("store 3");
    let want = plain(&f);
    let (h0, s0) = (c(&cache.counters.hit), c(&cache.counters.stale));
    assert_eq!(cached(&cache, &f), want, "one day changed");
    assert_eq!(
        (c(&cache.counters.hit) - h0, c(&cache.counters.stale) - s0),
        (6, 1)
    );
    let h1 = c(&cache.counters.hit);
    assert_eq!(cached(&cache, &f), want, "and again");
    assert_eq!(c(&cache.counters.hit) - h1, 7);
}

#[test]
fn damaged_files_are_refused_and_rewritten() {
    let f = fix();
    let cache = new_cache(&f, 1 << 30);
    let want = plain(&f);
    cached(&cache, &f);
    let files = bd_files(&f.cache_dir);
    let half = std::fs::read(&files[0]).expect("read");
    std::fs::write(&files[0], &half[..half.len() / 2]).expect("cut"); // too short
    let mut long = std::fs::read(&files[1]).expect("read");
    long.extend_from_slice(b"junk");
    std::fs::write(&files[1], &long).expect("long"); // too long
    let mut ver = std::fs::read(&files[2]).expect("read");
    ver[4] ^= 0xFF; // another format version
    std::fs::write(&files[2], &ver).expect("ver");
    let mut key = std::fs::read(&files[3]).expect("read");
    key[24] ^= 0x01; // the CRC of the chunk
    std::fs::write(&files[3], &key).expect("key");
    std::fs::write(&files[4], b"").expect("empty");
    let (b0, s0, h0) = (
        c(&cache.counters.bad),
        c(&cache.counters.stale),
        c(&cache.counters.hit),
    );
    assert_eq!(cached(&cache, &f), want, "after the damage");
    assert_eq!(
        (
            c(&cache.counters.bad) - b0,
            c(&cache.counters.stale) - s0,
            c(&cache.counters.hit) - h0
        ),
        (3, 2, 2)
    );
    let h1 = c(&cache.counters.hit);
    assert_eq!(cached(&cache, &f), want, "rewritten");
    assert_eq!(c(&cache.counters.hit) - h1, 7);
}

#[test]
fn the_cap_stops_writing_not_reading() {
    let f = fix();
    let want = plain(&f);
    let one = (64 + 5 * 1440 * 8) as u64;
    let none = new_cache(&f, 0);
    assert_eq!(cached(&none, &f), want);
    assert_eq!(
        (c(&none.counters.written), c(&none.counters.skipped)),
        (0, 7)
    );
    assert!(bd_files(&f.cache_dir).is_empty());
    let three = new_cache(&f, 3 * one);
    assert_eq!(cached(&three, &f), want);
    assert_eq!(
        (c(&three.counters.written), c(&three.counters.skipped)),
        (3, 4)
    );
    assert_eq!(bd_files(&f.cache_dir).len(), 3);
    // reading goes on after the stop: the three files hit, the rest is unpacked
    let h = c(&three.counters.hit);
    assert_eq!(cached(&three, &f), want);
    assert_eq!(c(&three.counters.hit) - h, 3);
}

#[test]
fn two_stores_of_one_coin_do_not_share_files() {
    let f = fix();
    let cache = new_cache(&f, 1 << 30);
    cached(&cache, &f);
    let other = f.store.parent().expect("dir").join("other").join("AAA.m42");
    std::fs::create_dir_all(other.parent().expect("dir")).expect("mkdir");
    std::fs::write(&other, store_of(40)).expect("other store");
    let h = RefHead {
        t0_ms: f.head.t0_ms,
        end_ms: f.head.end_ms,
        fund_last_min: f.head.fund_last_min,
        store: other.clone(),
    };
    let rf = f.store.parent().expect("dir").join("OTHER.b42");
    std::fs::write(&rf, ref_bytes(N_MIN, &h)).expect("ref");
    let (n, cc, fu) = read_b42(&rf).expect("plain");
    let want = full_bytes(n, &cc, &fu);
    let hit0 = c(&cache.counters.hit);
    let (n2, c2, f2) = cache.read_window(&h, N_MIN).expect("other");
    assert_eq!(full_bytes(n2, &c2, &f2), want);
    assert_eq!(
        c(&cache.counters.hit),
        hit0,
        "no hit on the other store's days"
    );
    assert_eq!(bd_files(&f.cache_dir).len(), 14);
}

#[test]
fn off_unless_the_switch_is_set() {
    assert!(BarsCache::parse(|_| None).is_none());
    assert!(BarsCache::parse(|k| (k == "P42_BARS").then(|| "0".to_string())).is_none());
    assert!(BarsCache::parse(|k| (k == "P42_BARS").then(String::new)).is_none());
    assert!(BarsCache::parse(|k| (k == "P42_BARS").then(|| "/x".to_string())).is_some());
}

/// A full `.b42` read in blocks gives the columns and funding rows of the whole-file read; a reference is left to the caller; a cut file is an error.
#[test]
fn full_file_streamed_equals_the_whole_file_read() {
    let f = fix();
    let (n, cols, fund) = read_b42(&f.rf).expect("plain");
    let bytes = full_bytes(n, &cols, &fund);
    let full = f.store.parent().expect("dir").join("FULL.b42");
    std::fs::write(&full, &bytes).expect("full");
    let cache = new_cache(&f, 1 << 30);
    let (n1, c1, f1) = read_b42(&full).expect("whole");
    let (n2, c2, f2) = cache
        .read_full_streamed(&full)
        .expect("streamed")
        .expect("a full file");
    assert_eq!(full_bytes(n1, &c1, &f1), full_bytes(n2, &c2, &f2));
    assert_eq!(full_bytes(n2, &c2, &f2), bytes);
    assert_eq!(c(&cache.counters.full), 1);
    assert!(cache.read_full_streamed(&f.rf).expect("ref").is_none());
    let cut = f.store.parent().expect("dir").join("CUT.b42");
    std::fs::write(&cut, &bytes[..bytes.len() / 2]).expect("cut");
    assert!(cache.read_full_streamed(&cut).is_err());
    // funding rows cut inside the last record
    let tail = f.store.parent().expect("dir").join("TAIL.b42");
    std::fs::write(&tail, &bytes[..bytes.len() - 7]).expect("tail");
    assert!(cache.read_full_streamed(&tail).is_err());
}
