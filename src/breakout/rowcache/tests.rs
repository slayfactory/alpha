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
