//! TK-899 (B2): the merged minute-bar store — day chunk round trip, a window reference = the full `.b42` it replaces.
use super::bars42::{
    decode_day, encode_day, full_bytes, read_b42, ref_bytes, store_bytes, RefHead,
};
use super::data::{t0_ms, Cols, Fund, MIN_MS, N_MIN};

const D: usize = 1440;

/// A deterministic day with holes (zero minutes), zero-volume minutes and big turnover values.
pub(super) fn day(seed: i64) -> [i64; 5 * D] {
    let mut v = [0i64; 5 * D];
    let mut x = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    let mut px = 1_234_500_000 + seed * 1000;
    for i in 0..D {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        if (x >> 33).rem_euclid(17) == 0 {
            continue; // a hole
        }
        let step = (x >> 40).rem_euclid(2001) - 1000;
        let o = px;
        let c = (px + step).max(1);
        let h = o.max(c) + (x >> 20).rem_euclid(500);
        let l = (o.min(c) - (x >> 10).rem_euclid(500)).max(1);
        v[i] = o;
        v[D + i] = h;
        v[2 * D + i] = l;
        v[3 * D + i] = c;
        v[4 * D + i] = if (x >> 50).rem_euclid(9) == 0 {
            0
        } else {
            (x >> 3).rem_euclid(9_000_000_000_000)
        };
        px = c;
    }
    v
}

#[test]
fn day_chunk_round_trip_exact() {
    for s in 0..20 {
        let d = day(s);
        let z = encode_day(&d, 3).expect("enc");
        let mut back = [0i64; 5 * D];
        decode_day(&z, &mut back).expect("dec");
        assert_eq!(d[..], back[..], "seed {s}");
    }
}

/// A window grid with data on days 1..8 (store days 8..12 beyond the window's data end), funding before and after the window's last row:
/// the reference into a store holding days 0..12 reads back byte-equal to the full file of the window.
#[test]
fn reference_reads_as_full_b42() {
    let t0 = t0_ms();
    let t0_day = (t0 / 86_400_000) as i32;
    let end_day = 8usize; // the window's data: grid days 1..=7 (the store's days inside the window)
    let mut cols = Cols::new();
    let mut days = Vec::new();
    for gd in 0..12usize {
        let d = day(gd as i64 + 7);
        if (1..end_day).contains(&gd) {
            for k in 0..D {
                let i = gd * D + k;
                cols.o[i] = d[k];
                cols.h[i] = d[D + k];
                cols.l[i] = d[2 * D + k];
                cols.c[i] = d[3 * D + k];
                cols.qv[i] = d[4 * D + k];
            }
        }
        if gd >= 1 {
            days.push((t0_day + gd as i32, encode_day(&d, 3).expect("enc")));
        }
    }
    days.insert(0, (t0_day - 1, encode_day(&day(99), 3).expect("enc"))); // a day before the grid
    let t0_min = t0 / MIN_MS;
    let fund_all: Vec<(i64, i64, i64)> = (0..30)
        .map(|k| (t0_min - 480 + k * 480, 10_000 + k, 5_000_000_000 + k))
        .collect();
    let last = t0_min + 480 * 20; // the window's funding ended here
    let fund: Vec<Fund> = fund_all
        .iter()
        .filter(|f| f.0 >= t0_min && f.0 <= last)
        .map(|f| Fund {
            min: (f.0 - t0_min) as u32,
            rate_e8: f.1,
            mark: f.2,
        })
        .collect();
    let tmp = tempfile::tempdir().expect("tmp");
    let store = tmp.path().join("AAA.m42");
    std::fs::write(&store, store_bytes(&days, &fund_all)).expect("store");
    let r = tmp.path().join("AAA.b42");
    let h = RefHead {
        t0_ms: t0,
        end_ms: t0 + end_day as i64 * 86_400_000,
        fund_last_min: last,
        store,
    };
    std::fs::write(&r, ref_bytes(N_MIN, &h)).expect("ref");
    let (n, c2, f2) = read_b42(&r).expect("read ref");
    assert_eq!(full_bytes(n, &c2, &f2), full_bytes(N_MIN, &cols, &fund));
    let full = tmp.path().join("BBB.b42");
    std::fs::write(&full, full_bytes(N_MIN, &cols, &fund)).expect("full");
    let (n3, c3, f3) = read_b42(&full).expect("read full");
    assert_eq!(full_bytes(n3, &c3, &f3), full_bytes(N_MIN, &cols, &fund));
}

/// A reference written for another grid start stops the read (the window's `P42_T0` must be set).
#[test]
fn reference_with_other_t0_fails() {
    let tmp = tempfile::tempdir().expect("tmp");
    let store = tmp.path().join("AAA.m42");
    std::fs::write(&store, store_bytes(&[], &[])).expect("store");
    let r = tmp.path().join("AAA.b42");
    let h = RefHead {
        t0_ms: t0_ms() + 86_400_000,
        end_ms: t0_ms() + 2 * 86_400_000,
        fund_last_min: -1,
        store,
    };
    std::fs::write(&r, ref_bytes(N_MIN, &h)).expect("ref");
    assert!(read_b42(&r).is_err());
}

/// `bars-ref`: a reference for every store coin with a day inside [T0, end); bars cut at `end`, funding of the whole grid kept.
#[test]
fn write_refs_cuts_at_end() {
    use super::bars42::write_refs;
    let t0 = t0_ms();
    let t0_day = (t0 / 86_400_000) as i32;
    let tmp = tempfile::tempdir().expect("tmp");
    let st = tmp.path().join("store");
    std::fs::create_dir_all(&st).expect("mkdir");
    let days: Vec<(i32, Vec<u8>)> = (0..4)
        .map(|k| (t0_day + k, encode_day(&day(i64::from(k)), 3).expect("enc")))
        .collect();
    let fund = vec![(t0 / MIN_MS + 10, 7, 8)];
    std::fs::write(st.join("AAA.m42"), store_bytes(&days, &fund)).expect("w");
    std::fs::write(
        st.join("BBB.m42"),
        store_bytes(&[(t0_day - 5, encode_day(&day(5), 3).expect("enc"))], &[]),
    )
    .expect("w");
    let out = tmp.path().join("ref");
    let end = super::data::day_string(2);
    assert_eq!(write_refs(&st, &out, &end, None).expect("refs"), 1);
    let (n, c, f) = read_b42(&out.join("AAA.b42")).expect("read");
    assert_eq!(n, N_MIN);
    let d0 = day(0);
    assert_eq!(c.o[..D], d0[..D]);
    assert!(c.o[2 * D..].iter().all(|&x| x == 0));
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].min, f[0].rate_e8, f[0].mark), (10, 7, 8));
}
