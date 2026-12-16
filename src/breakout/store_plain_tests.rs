//! TK-1115: the plain tick cache (`store/plain.rs`) — the columns read from it equal the unpacked `.tk` byte for byte, a stale or damaged file is
//! refused (never served), the cap stops writing and not reading, the switch parses.

use super::store::{DayTrades, PlainOpts, SrcMeta, StoreOpts, TickStore};
use super::tick::{LoadStat, Tick, DAY_MS};
use std::path::Path;

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 11
    }
}

/// A day of `n` ticks: sorted times (the codec's own rule), steps of the price grid, both sides of `bm`, the first at `off = 0` when asked.
fn day(seed: u64, n: usize, base: i64, step: i64) -> Vec<Tick> {
    let mut r = Lcg(seed);
    let (mut px, mut off) = (base, 0u64);
    (0..n)
        .map(|i| {
            px = (px + (r.next() % 21) as i64 * step - 10 * step).max(step);
            off = if i == 0 { 0 } else { off + r.next() % 400 };
            Tick::new(px, off.min(DAY_MS as u64 - 1) as u32, r.next() % 2 == 1)
        })
        .collect()
}

fn stat(n: usize) -> LoadStat {
    LoadStat {
        files: 1,
        rows: n as u64 + 4,
        unsorted_files: 1,
        out_of_day: 3,
        bad_rows: 2,
        errors: 0,
    }
}

fn zip_meta(size: u64) -> SrcMeta {
    SrcMeta {
        size,
        mtime_s: 1_700_000_000,
        mtime_ns: 123_456_789,
    }
}

fn store(dir: &Path, plain: Option<(&Path, u64)>) -> TickStore {
    let p = plain.map(|(d, cap_gb)| PlainOpts {
        dir: d.to_path_buf(),
        cap_gb,
        min_free_gb: 0,
    });
    TickStore::open_with(
        &StoreOpts {
            dir: dir.to_path_buf(),
            cap_gb: 1,
            min_free_gb: 0,
        },
        p.as_ref(),
    )
    .expect("store")
}

fn put(st: &TickStore, name: &str, date: &str, meta: &SrcMeta, t: &[Tick]) {
    st.write(
        name,
        date,
        meta,
        &DayTrades {
            ticks: t.to_vec(),
            qty: vec![10; t.len()],
            qty_dec: 1,
            flags: 0,
            stat: stat(t.len()),
        },
    );
}

fn fields(s: &LoadStat) -> [u64; 6] {
    [
        s.files,
        s.rows,
        s.unsorted_files,
        s.out_of_day,
        s.bad_rows,
        s.errors,
    ]
}

#[test]
fn plain_columns_equal_the_unpacked_day() {
    let tmp = tempfile::tempdir().expect("tmp");
    let (tk_dir, px_dir) = (tmp.path().join("tk"), tmp.path().join("px"));
    let st = store(&tk_dir, Some((&px_dir, 1)));
    let bare = store(&tk_dir, None);
    let date = "2026-09-15";
    let cases: Vec<(&str, Vec<Tick>)> = vec![
        ("EMPTYUSDT", Vec::new()),
        ("ONEUSDT", vec![Tick::new(123_456_789, 0, true)]),
        (
            "EDGEUSDT",
            vec![
                Tick::new(1, 0, false),
                Tick::new(i64::MAX / 4, 0, true),
                Tick::new(7, DAY_MS as u32 - 1, true),
                Tick::new(7, DAY_MS as u32 - 1, false),
            ],
        ),
        ("BTCUSDT", day(1, 5000, 8_357_680_000_000, 10_000)),
        ("LOWUSDT", day(2, 3001, 91_600, 1)),
    ];
    for (i, (name, t)) in cases.iter().enumerate() {
        let meta = zip_meta(10 + i as u64);
        put(&st, name, date, &meta, t);
        let first = st.read(name, date, &meta).expect("first read: unpack");
        assert!(
            st.plain_path(name, date).is_some_and(|p| p.exists()),
            "{name}: the plain file is written by the first read"
        );
        let second = st.read(name, date, &meta).expect("second read: plain");
        let want = bare.read(name, date, &meta).expect("no cache");
        assert_eq!(first.0, *t, "{name}: unpacked");
        assert_eq!(second.0, *t, "{name}: plain, tick for tick");
        assert_eq!(second.0, want.0, "{name}: plain = decode");
        assert_eq!(fields(&second.1), fields(&want.1), "{name}: load counters");
        assert_eq!(
            fields(&second.1),
            [1, t.len() as u64 + 4, 1, 3, 2, 0],
            "{name}: the counters of the day"
        );
        for (a, b) in second.0.iter().zip(t) {
            let (pa, pb) = (a.px, b.px);
            assert_eq!((pa, a.off(), a.bm()), (pb, b.off(), b.bm()));
        }
    }
    let c = st.plain_counters().expect("plain on");
    assert_eq!(
        (c.hit, c.written, c.stale, c.bad, c.skipped, c.write_err),
        (5, 5, 0, 0, 0, 0)
    );
    let (days, ticks, ..) = st.tk_unpack();
    assert_eq!(days, 5, "the second reads did not unpack");
    assert_eq!(
        ticks,
        cases.iter().map(|(_, t)| t.len() as u64).sum::<u64>()
    );
    assert!(bare.plain_counters().is_none());
}

#[test]
fn plain_refuses_a_stale_key_and_rewrites_it() {
    let tmp = tempfile::tempdir().expect("tmp");
    let st = store(&tmp.path().join("tk"), Some((&tmp.path().join("px"), 1)));
    let (name, date) = ("ABCUSDT", "2026-09-15");
    let (t1, t2) = (day(3, 2000, 50_000_000, 100), day(4, 2600, 60_000_000, 100));
    put(&st, name, date, &zip_meta(10), &t1);
    assert_eq!(st.read(name, date, &zip_meta(10)).expect("unpack").0, t1);
    assert_eq!(st.read(name, date, &zip_meta(10)).expect("plain").0, t1);
    assert_eq!(st.plain_counters().expect("on").hit, 1);

    // the zip changed (size, then mtime): the `.tk` is stale, the plain file is refused in the same moment, nothing is served
    assert!(st.read(name, date, &zip_meta(11)).is_none());
    let mut m = zip_meta(10);
    m.mtime_ns += 1;
    assert!(st.read(name, date, &m).is_none());
    let c = st.plain_counters().expect("on");
    assert_eq!((c.stale, c.hit, c.written), (2, 1, 1));
    assert_eq!(st.read(name, date, &zip_meta(10)).expect("still ok").0, t1);

    // the `.tk` rewritten (another day under the same zip key: other size, mtime): the plain file is refused, the new day is unpacked and rewritten
    put(&st, name, date, &zip_meta(10), &t2);
    assert_eq!(st.read(name, date, &zip_meta(10)).expect("new").0, t2);
    let c = st.plain_counters().expect("on");
    assert_eq!((c.stale, c.written), (3, 2));
    assert_eq!(st.read(name, date, &zip_meta(10)).expect("plain").0, t2);
    assert_eq!(st.plain_counters().expect("on").hit, 3);
}

/// The plain file with one 4-byte word of the header changed (`at` = byte offset) is refused as stale and rewritten, the day served is the true one.
fn patched_header_is_refused(at: usize) {
    let tmp = tempfile::tempdir().expect("tmp");
    let st = store(&tmp.path().join("tk"), Some((&tmp.path().join("px"), 1)));
    let (name, date, meta) = ("ABCUSDT", "2026-09-15", zip_meta(10));
    let t = day(5, 1500, 50_000_000, 100);
    put(&st, name, date, &meta, &t);
    st.read(name, date, &meta).expect("unpack");
    let p = st.plain_path(name, date).expect("path");
    let mut b = std::fs::read(&p).expect("file");
    b[at] ^= 0x01;
    std::fs::write(&p, &b).expect("patch");
    assert_eq!(st.read(name, date, &meta).expect("served").0, t);
    let c = st.plain_counters().expect("on");
    assert_eq!(
        (c.stale, c.hit, c.written),
        (1, 0, 2),
        "refused at byte {at}"
    );
    assert_eq!(std::fs::read(&p).expect("file"), {
        b[at] ^= 0x01;
        b
    });
}

#[test]
fn plain_refuses_another_store_or_plain_version() {
    patched_header_is_refused(4); // PLAIN_VERSION
    patched_header_is_refused(8); // STORE_VERSION
    patched_header_is_refused(16); // size of the `.tk`
    patched_header_is_refused(24); // mtime seconds of the `.tk`
    patched_header_is_refused(40); // size of the zip
    patched_header_is_refused(56); // mtime nanoseconds of the zip
}

#[test]
fn plain_refuses_a_damaged_file_and_serves_the_true_day() {
    let tmp = tempfile::tempdir().expect("tmp");
    let st = store(&tmp.path().join("tk"), Some((&tmp.path().join("px"), 1)));
    let (name, date, meta) = ("ABCUSDT", "2026-09-15", zip_meta(10));
    let t = day(6, 1200, 50_000_000, 100);
    put(&st, name, date, &meta, &t);
    st.read(name, date, &meta).expect("unpack");
    let p = st.plain_path(name, date).expect("path");
    let good = std::fs::read(&p).expect("file");
    let n = t.len();
    let mut over = good.clone();
    let last = over.len() - 4;
    over[last..].copy_from_slice(&(DAY_MS as u32).to_le_bytes()); // a time outside the day
    let mut magic = good.clone();
    magic[0] = b'Z';
    let damaged = [
        good[..good.len() - 1].to_vec(),
        [good.clone(), vec![0u8]].concat(),
        good[..40].to_vec(),
        Vec::new(),
        over,
        magic,
    ];
    for (i, bad) in damaged.iter().enumerate() {
        std::fs::write(&p, bad).expect("damage");
        let got = st.read(name, date, &meta).expect("true day served");
        assert_eq!(got.0, t, "case {i}: the `.tk` decides");
        assert_eq!(
            std::fs::read(&p).expect("file"),
            good,
            "case {i}: rewritten"
        );
        assert_eq!(st.plain_counters().expect("on").bad, i as u64 + 1);
    }
    assert_eq!(good.len(), 96 + 12 * n);
}

#[test]
fn plain_cap_stops_writing_not_reading() {
    let tmp = tempfile::tempdir().expect("tmp");
    let (tk, px) = (tmp.path().join("tk"), tmp.path().join("px"));
    let capped = store(&tk, Some((&px, 0)));
    let (name, date, meta) = ("ABCUSDT", "2026-09-15", zip_meta(10));
    let t = day(7, 800, 50_000_000, 100);
    put(&capped, name, date, &meta, &t);
    assert_eq!(capped.read(name, date, &meta).expect("unpack").0, t);
    assert_eq!(capped.read(name, date, &meta).expect("unpack").0, t);
    let c = capped.plain_counters().expect("on");
    assert_eq!((c.written, c.hit, c.skipped), (0, 0, 2));
    assert!(capped.summary().contains("(read-only)"));
    assert!(!capped.plain_path(name, date).is_some_and(|p| p.exists()));

    // a file already there is still read when the cache is over the cap
    let open = store(&tk, Some((&px, 1)));
    open.read(name, date, &meta).expect("unpack");
    assert!(open.plain_path(name, date).is_some_and(|p| p.exists()));
    let over = store(&tk, Some((&px, 0)));
    assert_eq!(over.read(name, date, &meta).expect("plain").0, t);
    assert_eq!(over.plain_counters().expect("on").hit, 1);
}

#[test]
fn plain_without_the_tk_file_is_not_used() {
    let tmp = tempfile::tempdir().expect("tmp");
    let st = store(&tmp.path().join("tk"), Some((&tmp.path().join("px"), 1)));
    let (name, date, meta) = ("ABCUSDT", "2026-09-15", zip_meta(10));
    put(&st, name, date, &meta, &day(8, 500, 50_000_000, 100));
    st.read(name, date, &meta).expect("unpack");
    std::fs::remove_file(
        tmp.path()
            .join("tk")
            .join(name)
            .join(format!("{name}-{date}.tk")),
    )
    .expect("remove");
    assert!(
        st.read(name, date, &meta).is_none(),
        "no `.tk` — the caller reads the zip"
    );
}

#[test]
fn plain_switch_parses() {
    let env = |kv: &'static [(&'static str, &'static str)]| {
        PlainOpts::parse(move |k| {
            kv.iter()
                .find(|(a, _)| *a == k)
                .map(|(_, v)| (*v).to_string())
        })
    };
    assert!(env(&[]).is_none());
    assert!(env(&[("P42_PLAIN", "")]).is_none());
    assert!(env(&[("P42_PLAIN", "0")]).is_none());
    let o = env(&[("P42_PLAIN", "/data/px")]).expect("on");
    assert_eq!(
        (o.dir.to_str(), o.cap_gb, o.min_free_gb),
        (Some("/data/px"), 25, 10)
    );
    let o = env(&[
        ("P42_PLAIN", "/data/px"),
        ("P42_PLAIN_CAP_GB", "7"),
        ("P42_PLAIN_MIN_FREE_GB", "x"),
    ])
    .expect("on");
    assert_eq!((o.cap_gb, o.min_free_gb), (7, 10));
}

#[test]
fn plain_two_stores_keep_their_own_files() {
    let tmp = tempfile::tempdir().expect("tmp");
    let px = tmp.path().join("px");
    let (a, b) = (
        store(&tmp.path().join("root-a/ticks"), Some((&px, 1))),
        store(&tmp.path().join("root-b/ticks"), Some((&px, 1))),
    );
    let (name, date) = ("ABCUSDT", "2026-09-15");
    let (ta, tb) = (day(9, 700, 50_000_000, 100), day(10, 900, 50_000_000, 100));
    put(&a, name, date, &zip_meta(10), &ta);
    put(&b, name, date, &zip_meta(20), &tb);
    for _ in 0..3 {
        assert_eq!(a.read(name, date, &zip_meta(10)).expect("a").0, ta);
        assert_eq!(b.read(name, date, &zip_meta(20)).expect("b").0, tb);
    }
    let (ca, cb) = (
        a.plain_counters().expect("a"),
        b.plain_counters().expect("b"),
    );
    assert_eq!((ca.stale, ca.written, ca.hit), (0, 1, 2));
    assert_eq!((cb.stale, cb.written, cb.hit), (0, 1, 2));
    assert_ne!(a.plain_path(name, date), b.plain_path(name, date));
    assert!(a.plain_path(name, date).expect("a").starts_with(&px));
}
