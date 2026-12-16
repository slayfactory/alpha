use super::*;

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rowcache-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

#[test]
fn a_stored_record_is_read_back_and_counted() {
    let d = tmp("a");
    let c = RowCache::new(d.clone(), "s".into(), 0);
    assert_eq!(c.lookup(Kind::Row, "k1"), None);
    c.store(Kind::Row, "k1", &[1, 2, 3, 4]);
    assert_eq!(c.lookup(Kind::Row, "k1"), Some(vec![1, 2, 3, 4]));
    assert_eq!(c.hits(Kind::Row), 1);
    assert_eq!(c.hits(Kind::Ext), 0);
    // an empty payload is a record too
    c.store(Kind::Ext, "k2", &[]);
    assert_eq!(c.lookup(Kind::Ext, "k2"), Some(vec![]));
    let _ = fs::remove_dir_all(d);
}

#[test]
fn another_key_or_stamp_or_kind_does_not_read_the_record() {
    let d = tmp("b");
    let c = RowCache::new(d.clone(), "s1".into(), 0);
    c.store(Kind::Row, "k", &[9]);
    assert_eq!(c.lookup(Kind::Row, "k2"), None);
    assert_eq!(c.lookup(Kind::Cols, "k"), None);
    // the same directory under another stamp (another binary, other data): nothing is shared
    let c2 = RowCache::new(d.clone(), "s2".into(), 0);
    assert_eq!(c2.lookup(Kind::Row, "k"), None);
    assert_eq!(c.lookup(Kind::Row, "k"), Some(vec![9]));
    let _ = fs::remove_dir_all(d);
}

#[test]
fn a_damaged_file_is_a_miss_not_a_value() {
    let d = tmp("c");
    let c = RowCache::new(d.clone(), "s".into(), 0);
    c.store(Kind::Row, "k", &[5, 6, 7]);
    let full = c.full("k");
    let p = c.path(Kind::Row, &full);
    let mut b = fs::read(&p).unwrap();
    let n = b.len();
    b[n - 12] ^= 0xff; // a payload byte
    fs::write(&p, &b).unwrap();
    assert_eq!(c.lookup(Kind::Row, "k"), None);
    fs::write(&p, &b[..n - 3]).unwrap(); // cut short
    assert_eq!(c.lookup(Kind::Row, "k"), None);
    let _ = fs::remove_dir_all(d);
}

#[test]
fn the_sampled_check_comes_every_nth_hit_and_a_difference_is_counted() {
    let c = RowCache::new(tmp("d"), "s".into(), 3);
    let due: Vec<bool> = (0..7).map(|_| c.verify_due()).collect();
    assert_eq!(due, [false, false, true, false, false, true, false]);
    assert_eq!(c.bad(), 0);
    c.verified_ok();
    c.mismatch("row k");
    assert_eq!(c.bad(), 1);
    assert!(c.summary().contains("differing 1"));
    let never = RowCache::new(tmp("e"), "s".into(), 0);
    assert!(!(0..10).any(|_| never.verify_due()));
}

#[test]
fn a_file_stamp_changes_with_the_content_and_is_a_dash_without_a_file() {
    let d = tmp("f");
    fs::create_dir_all(&d).unwrap();
    let p = d.join("x");
    assert_eq!(file_stamp(&p), "-");
    fs::write(&p, b"a").unwrap();
    let s1 = file_stamp(&p);
    fs::write(&p, b"abc").unwrap();
    assert_ne!(s1, file_stamp(&p));
    let _ = fs::remove_dir_all(d);
}

fn bump(p: &Path, secs: u64) {
    // a rewrite in place with an unchanged length: only the mtime tells (the clock's step can be coarse, so it is moved by hand)
    let t = SystemTime::now() + Duration::from_secs(secs);
    fs::OpenOptions::new()
        .write(true)
        .open(p)
        .unwrap()
        .set_modified(t)
        .unwrap();
}

fn bar_files(d: &Path) -> Vec<(String, PathBuf)> {
    ["AAAUSDT", "BTCUSDT"]
        .iter()
        .map(|n| (n.to_string(), d.join(format!("{n}.b42"))))
        .collect()
}

#[test]
fn a_bar_file_rewritten_in_place_is_a_miss_the_unchanged_set_is_a_hit() {
    // the verifier's case (TK-1115 part LS): the `.b42` is rewritten in place, the directory's mtime does not move, the row must not hit
    let d = tmp("g");
    let bars = d.join("cache");
    fs::create_dir_all(&bars).unwrap();
    fs::write(bars.join("AAAUSDT.b42"), b"bars-a-1").unwrap();
    fs::write(bars.join("BTCUSDT.b42"), b"bars-b-1").unwrap();
    fs::write(bars.join("tick-sizes.csv"), b"sym,from_ms,tick_e8\n").unwrap();
    let files = bar_files(&bars);
    let s1 = bars_stamp(&files, &bars);
    assert_eq!(
        s1,
        bars_stamp(&files, &bars),
        "the same files, the same stamp"
    );
    let a = RowCache::new(d.join("rc"), format!("v1|{s1}"), 0);
    a.store(Kind::Row, "k", &[7, 7]);
    assert_eq!(a.lookup(Kind::Row, "k"), Some(vec![7, 7]));
    let again = RowCache::new(d.join("rc"), format!("v1|{}", bars_stamp(&files, &bars)), 0);
    assert_eq!(
        again.lookup(Kind::Row, "k"),
        Some(vec![7, 7]),
        "unchanged inputs: a hit"
    );
    // 1: the same length, other bytes (a rebuilt bar file), only the mtime differs
    fs::write(bars.join("AAAUSDT.b42"), b"bars-a-2").unwrap();
    bump(&bars.join("AAAUSDT.b42"), 5);
    let s2 = bars_stamp(&files, &bars);
    assert_ne!(s1, s2);
    let b = RowCache::new(d.join("rc"), format!("v1|{s2}"), 0);
    assert_eq!(
        b.lookup(Kind::Row, "k"),
        None,
        "a bar file rewritten in place: a miss"
    );
    // 2: another length
    fs::write(bars.join("BTCUSDT.b42"), b"bars-b-longer").unwrap();
    let s3 = bars_stamp(&files, &bars);
    assert_ne!(s2, s3);
    // 3: the exchange price-step file
    fs::write(
        bars.join("tick-sizes.csv"),
        b"sym,from_ms,tick_e8\nAAAUSDT,0,10\n",
    )
    .unwrap();
    assert_ne!(s3, bars_stamp(&files, &bars));
    let _ = fs::remove_dir_all(d);
}

#[test]
fn the_start_drops_old_binary_directories_and_the_oldest_records_over_the_cap() {
    let d = tmp("h");
    let (cur, other, flat) = (d.join("bin-cur"), d.join("bin-old"), d.join("ext"));
    for p in [&other, &flat] {
        fs::create_dir_all(p.join("00")).unwrap();
        fs::write(p.join("00").join("x"), b"zz").unwrap();
    }
    let c = RowCache::new(cur.clone(), "s".into(), 0);
    for i in 0..10_u8 {
        c.store(Kind::Row, &format!("k{i}"), &[i; 1000]);
        // record i was written i seconds after record 0
        let p = c.path(Kind::Row, &c.full(&format!("k{i}")));
        let t = SystemTime::now() - Duration::from_secs(100 - u64::from(i));
        fs::OpenOptions::new()
            .write(true)
            .open(p)
            .unwrap()
            .set_modified(t)
            .unwrap();
    }
    let one = fs::metadata(c.path(Kind::Row, &c.full("k0")))
        .unwrap()
        .len();
    // a fresh directory of another binary stays (it may still be written), the current one is within the cap
    let note = gc(&d, &cur, one * 20, SystemTime::now());
    assert!(other.exists() && flat.exists(), "{note}");
    assert!(
        (0..10).all(|i| c.lookup(Kind::Row, &format!("k{i}")).is_some()),
        "{note}"
    );
    // two hours later the other directories are old and go; the cap of 5 records takes the oldest ones, down to a tenth under it
    let later = SystemTime::now() + Duration::from_secs(7200);
    let note = gc(&d, &cur, one * 5, later);
    assert!(!other.exists() && !flat.exists() && cur.exists(), "{note}");
    assert!(note.contains("2 old directories"), "{note}");
    let kept: Vec<u8> = (0..10_u8)
        .filter(|i| c.lookup(Kind::Row, &format!("k{i}")).is_some())
        .collect();
    assert_eq!(
        kept,
        vec![6, 7, 8, 9],
        "the oldest records go first, the newest stay: {note}"
    );
    let _ = fs::remove_dir_all(d);
}
