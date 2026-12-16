//! TK-1108 part T: tests of the mapped table (`table_map.rs`): the mapped table is the parsed table, row by row and index by index; a map that does not belong to its sources is refused;
//! the converter; the columns' copy-on-write; the heap form of other platforms.

use super::map::{self, Col, Conv, MAP_FILE};
use super::parwrite::Cfg;
use super::{build_idx, walk_tape, Fnd, Lot, Sig, Table, F_DROPPED};
use std::fs;
use std::path::PathBuf;

struct Rng(u64);

impl Rng {
    fn step(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.step() % n
    }
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xgrid-xm-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

/// A table of random walks: dropped signals, a second lot now and then, funding rows, NaN references, ticks of every kind from `walk_tape`.
fn table(seed: u64, nsig: usize) -> Table {
    let mut r = Rng(seed);
    let mut t = Table::default();
    t.meta.window = format!("w{seed}");
    t.meta.format = "xgrid-table v1".into();
    t.meta.syms = vec!["AAA".into(), "BBB".into()];
    for i in 0..nsig {
        if r.below(7) == 0 {
            t.sigs.push(Sig {
                sig_ms: i as i64 * 1000,
                lot_lo: u32::MAX,
                flags: F_DROPPED,
                ref_net: f64::NAN,
                ..Sig::default()
            });
            continue;
        }
        let lot_lo = t.lots.len() as u32;
        for lot_no in 0..2 {
            if lot_no == 1 && r.below(3) == 0 {
                t.lots.push(Lot::default());
                continue;
            }
            let p0 = 1_000_000 + r.below(1000) as i64;
            let n = 1 + r.below(400);
            let mut p = p0;
            let tape: Vec<(i64, i64, bool)> = (1..=n)
                .map(|k| {
                    p += r.below(21) as i64 - 10 + 1;
                    (k as i64 * 10, p, r.below(2) == 0)
                })
                .collect();
            let mut it = tape.iter().copied();
            let tick_lo = t.ticks.len() as u32;
            let end = walk_tape(
                &mut || it.next(),
                0,
                1,
                (p0, p0 + 40, r.below(4) == 0),
                (5, false),
                i64::MAX,
                &mut t.ticks.vec_mut(),
            );
            let tick_hi = t.ticks.len() as u32;
            let fund_lo = t.fund.len() as u32;
            for _ in 0..r.below(3) {
                t.fund.push(Fnd {
                    ms: r.below(4000) as i64,
                    rate_e8: r.below(2000) as i64 - 1000,
                    mark: p0,
                });
            }
            t.lots.push(Lot {
                present: 1,
                imm: r.below(2) as u8,
                eod: u8::from(end.eod),
                pre: r.below(2) as u8,
                entry_ms: 0,
                p0,
                e: p0 + 1,
                trig_ms: 3,
                last_ms: end.last_ms,
                last_p: end.last_p,
                tick_lo,
                tick_hi,
                fund_lo,
                fund_hi: t.fund.len() as u32,
            });
        }
        t.sigs.push(Sig {
            sig_ms: i as i64 * 1000,
            lp: p0_of(&t, lot_lo) + 40,
            unit_tp: 7,
            unit_tr: 9,
            ref_net: if i % 5 == 0 { f64::NAN } else { 1.5 - i as f64 },
            ref_exit_ms: 99,
            level: i as u32,
            lot_lo,
            kid: (i % 4) as u32,
            ent_day: 20_000 + i as i32,
            sym: (i % 2) as u16,
            flags: 8,
            ref_kind: (i % 3) as u8,
        });
    }
    t.derive();
    t
}

fn p0_of(t: &Table, lot: u32) -> i64 {
    t.lots[lot as usize].p0
}

fn mapped_cols(t: &Table) -> bool {
    t.ticks.is_mapped()
        && t.idx.iter().all(|x| {
            x.hd.is_mapped()
                && x.hp.is_mapped()
                && x.smin.is_mapped()
                && x.rb.is_mapped()
                && x.nd.is_mapped()
                && x.rord.is_mapped()
                && x.rp.is_mapped()
                && x.rpo.is_mapped()
        })
}

#[test]
fn mapped_table_is_the_parsed_table() {
    for (k, (seed, n)) in [(1u64, 0usize), (2, 1), (3, 5), (4, 40), (5, 120)]
        .into_iter()
        .enumerate()
    {
        let built = table(seed, n);
        let dir = tmp(&format!("eq{k}"));
        built.write(&dir).unwrap();
        assert!(dir.join(MAP_FILE).exists());
        let m = Table::read(&dir).unwrap();
        assert!(
            mapped_cols(&m),
            "case {k}: Table::read gives the mapped columns"
        );
        let json = fs::read(dir.join("xtable.json")).unwrap();
        let meta = serde_json::from_slice(&json).unwrap();
        let p = Table::read_bin(&dir, meta).unwrap();
        assert!(!p.ticks.is_mapped());
        map::same(&m, &p).unwrap_or_else(|e| panic!("case {k}: mapped against parsed: {e:#}"));
        // and the builder's own table (its index derived by `derive`)
        map::same(&m, &built).unwrap_or_else(|e| panic!("case {k}: mapped against built: {e:#}"));
        assert_eq!(m.meta.window, built.meta.window);
        // the index is the one `build_idx` makes
        let fresh = build_idx(&m.lots, &m.ticks);
        assert_eq!(fresh.len(), m.idx.len());
        for (a, b) in fresh.iter().zip(m.idx.iter()) {
            assert!(a.hd == b.hd && a.rpo == b.rpo && a.t_ord == b.t_ord && a.nd == b.nd);
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn the_check_has_teeth() {
    // `same` must see a one-tick, one-index or one-row difference
    let a = table(11, 30);
    let mut b = a.clone();
    map::same(&a, &b).unwrap();
    let k = b.ticks.len() / 2;
    b.ticks[k].p += 1;
    assert!(map::same(&a, &b).is_err());
    let mut b = a.clone();
    b.idx[1].t_ord ^= 1;
    assert!(map::same(&a, &b).is_err());
    let mut b = a.clone();
    b.sigs[2].kid += 1;
    assert!(map::same(&a, &b).is_err());
    let mut b = a.clone();
    b.lots[0].last_p += 1;
    assert!(map::same(&a, &b).is_err());
    let mut b = a.clone();
    b.fund.push(Fnd::default());
    assert!(map::same(&a, &b).is_err());
}

#[test]
fn heap_form_is_the_same_table() {
    let built = table(21, 50);
    let dir = tmp("heap");
    built.write(&dir).unwrap();
    let json = fs::read(dir.join("xtable.json")).unwrap();
    let meta = serde_json::from_slice(&json).unwrap();
    let h = map::open_with(&dir, &meta, &json, true).unwrap().unwrap();
    assert!(mapped_cols(&h));
    map::same(&h, &built).unwrap();
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn clone_shares_and_mutation_copies() {
    let built = table(31, 20);
    let dir = tmp("cow");
    built.write(&dir).unwrap();
    let m = Table::read(&dir).unwrap();
    let c = m.ticks.clone();
    assert!(c.is_mapped());
    assert_eq!(
        c.as_ptr(),
        m.ticks.as_ptr(),
        "a clone of a mapped column shares the mapping"
    );
    let mut w = m.ticks.clone();
    w.push(Default::default());
    assert!(!w.is_mapped() && w.len() == m.ticks.len() + 1);
    assert_eq!(&w[..m.ticks.len()], m.ticks.as_slice());
    assert!(m.ticks.is_mapped() && c.len() == m.ticks.len());
    let mut v = m.ticks.clone();
    v[0].p += 1;
    assert!(!v.is_mapped() && v[0].p == m.ticks[0].p + 1 && m.ticks.is_mapped());
    {
        let mut g = m.idx[0].hp.clone();
        let n0 = g.len();
        g.vec_mut().push(7);
        assert_eq!((g.len(), g.last().copied()), (n0 + 1, Some(7)));
        assert!(m.idx[0].hp.is_mapped() && m.idx[0].hp.len() == n0);
    }
    // the mapping lives as long as any column of it
    let (keep, n, first) = (m.ticks.clone(), m.ticks.len(), m.ticks[0]);
    let idx0 = m.idx[0].hd.clone();
    drop(m);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!((keep.len(), keep[0]), (n, first));
    assert!(idx0.len() < 1_000_000);
    let e: Col<u32> = Col::default();
    assert!(e.is_empty() && !e.is_mapped());
    let f: Col<u32> = (0..5).collect();
    assert_eq!(f, vec![0, 1, 2, 3, 4]);
    assert_eq!((&f).into_iter().sum::<u32>(), 10);
}

#[test]
fn readers_on_threads_see_one_table() {
    let built = table(41, 80);
    let dir = tmp("thr");
    built.write(&dir).unwrap();
    let m = std::sync::Arc::new(Table::read(&dir).unwrap());
    let want: i64 = built.ticks.iter().map(|t| t.p ^ i64::from(t.seq)).sum();
    let hs: Vec<_> = (0..4)
        .map(|_| {
            let m = m.clone();
            std::thread::spawn(move || {
                let s: i64 = m.ticks.iter().map(|t| t.p ^ i64::from(t.seq)).sum();
                let h: usize = m.idx.iter().map(|x| x.hd.len() + x.rpo.len()).sum();
                (s, h)
            })
        })
        .collect();
    let h0: usize = built.idx.iter().map(|x| x.hd.len() + x.rpo.len()).sum();
    for h in hs {
        assert_eq!(h.join().unwrap(), (want, h0));
    }
    let _ = fs::remove_dir_all(&dir);
}

fn expect_refused(dir: &std::path::Path, what: &str, text: &str) {
    let e = Table::read(dir)
        .err()
        .unwrap_or_else(|| panic!("{what}: the map was used"));
    let msg = format!("{e:#}");
    assert!(
        msg.contains(text),
        "{what}: refused with `{msg}`, expected `{text}`"
    );
    assert!(
        msg.contains("xmap"),
        "{what}: the refusal names the repair: `{msg}`"
    );
}

fn patch(path: &std::path::Path, f: impl FnOnce(&mut Vec<u8>)) {
    let mut b = fs::read(path).unwrap();
    f(&mut b);
    fs::write(path, b).unwrap();
}

/// `patch` with the modification time put back: only the size and the probe of the bin can tell that it changed.
fn patch_keep_time(path: &std::path::Path, f: impl FnOnce(&mut Vec<u8>)) {
    let t = fs::metadata(path).unwrap().modified().unwrap();
    patch(path, f);
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(t)
        .unwrap();
}

#[test]
fn a_stale_or_damaged_map_is_refused_and_converted_again() {
    let a = table(51, 40);
    let b = table(52, 40);
    let dir = tmp("stale");
    a.write(&dir).unwrap();
    let xm = dir.join(MAP_FILE);
    let good = fs::read(&xm).unwrap();
    assert!(Table::read(&dir).is_ok());

    // another table written to the directory, the old map put back: its bin and json are not the ones the map was made from
    b.write(&dir).unwrap();
    fs::write(&xm, &good).unwrap();
    expect_refused(&dir, "other table", "stale");
    // the same json, another bin (the json hash matches, the bin does not)
    b.write(&dir).unwrap();
    let good_b = fs::read(&xm).unwrap();
    let json_b = fs::read(dir.join("xtable.json")).unwrap();
    a.write_bin(&dir).unwrap();
    fs::write(dir.join("xtable.json"), &json_b).unwrap();
    fs::write(&xm, &good_b).unwrap();
    expect_refused(&dir, "bin of another table", "xtable.bin");
    // only a byte of the bin (head), only a byte of the tail, only a length
    for (what, at) in [("head byte", 100usize), ("tail byte", usize::MAX)] {
        b.write(&dir).unwrap();
        patch_keep_time(&dir.join("xtable.bin"), |v| {
            let i = if at == usize::MAX { v.len() - 3 } else { at };
            v[i] ^= 0x55;
        });
        expect_refused(&dir, what, "stale");
    }
    b.write(&dir).unwrap();
    patch_keep_time(&dir.join("xtable.bin"), |v| v.push(0));
    expect_refused(&dir, "longer bin", "stale");
    // the json
    b.write(&dir).unwrap();
    patch(&dir.join("xtable.json"), |v| v.extend_from_slice(b"\n"));
    expect_refused(&dir, "json", "xtable.json");

    // the map's own bytes
    type Fx = Box<dyn Fn(&mut Vec<u8>)>;
    let cases: Vec<(&str, &str, Fx)> = vec![
        ("magic", "magic", Box::new(|v| v[0] = b'Y')),
        ("version", "map version", Box::new(|v| v[4] = 9)),
        ("layout", "layout", Box::new(|v| v[8] ^= 1)),
        (
            "short",
            "its header says",
            Box::new(|v| v.truncate(v.len() - 64)),
        ),
        (
            "tick section",
            "runs past",
            Box::new(|v| v[56 + 16 * 2 + 8 + 4] = 0x7f),
        ),
    ];
    for (what, text, f) in cases {
        b.write(&dir).unwrap();
        patch(&xm, |v| f(v));
        expect_refused(&dir, what, text);
    }
    // a lot range outside the ticks (the lot section starts at the page of the header: offset 512 + the signals)
    b.write(&dir).unwrap();
    let nsig = b.sigs.len();
    let lot0 = (512 + nsig * 72).div_ceil(64) * 64;
    patch(&xm, |v| {
        v[lot0 + 60..lot0 + 64].copy_from_slice(&u32::MAX.to_le_bytes())
    });
    let e = Table::read(&dir).err().unwrap();
    assert!(format!("{e:#}").contains("outside"), "{e:#}");

    // every one of these is repaired by the converter
    match map::convert(&dir, false).unwrap() {
        Conv::Written(n, _) => assert!(n > 0),
        c => panic!("the damaged map was not rewritten: {c:?}"),
    }
    let m = Table::read(&dir).unwrap();
    assert!(mapped_cols(&m));
    map::same(&m, &b).unwrap();
    let _ = fs::remove_dir_all(&dir);
}

/// A binary built before the map existed rewrites `xtable.bin` in place (same size, same json) and leaves `xtable.xm` standing. The probe of the bin is a sample (head, tail, three inner blocks), so a
/// change between its blocks is not seen by it; the modification time in the header is what refuses the map.
#[test]
fn a_bin_rewritten_in_place_is_refused_by_its_time() {
    let t = table(71, 1500);
    let dir = tmp("mtime");
    t.write(&dir).unwrap();
    let bin = dir.join("xtable.bin");
    let len = fs::metadata(&bin).unwrap().len();
    assert!(len > 140_000, "no byte outside the probe in {len} bytes");
    // a byte of the middle that no block of the probe covers (the first and the last 64 KB, three inner blocks of 4 KB over 1 MB)
    let sampled = |i: u64| {
        i < 65_536
            || i >= len - 65_536
            || (len > 1 << 20 && (1..4).any(|k| (len / 4 * k..len / 4 * k + 4096).contains(&i)))
    };
    let at = (len / 2..len).find(|&i| !sampled(i)).unwrap() as usize;
    assert!(Table::read(&dir).is_ok());
    let made = fs::metadata(&bin).unwrap().modified().unwrap();
    let set_time = |secs: u64| {
        let f = fs::OpenOptions::new().write(true).open(&bin).unwrap();
        f.set_modified(made + std::time::Duration::from_secs(secs))
            .unwrap();
    };
    // the middle byte changed in place, the time as a later rewrite leaves it (set, not waited for: a clock tick can be longer than this test)
    patch(&bin, |v| v[at] ^= 0x55);
    set_time(2);
    expect_refused(&dir, "middle byte, time later", "written again");
    // the byte put back: the content is the one of the map, the time still is not
    patch(&bin, |v| v[at] ^= 0x55);
    set_time(5);
    expect_refused(&dir, "content equal, time later", "written again");
    // the converter ties a new map to the file as it is now
    match map::convert(&dir, false).unwrap() {
        Conv::Written(n, why) => assert!(n > 0 && why.contains("written again"), "{n} {why}"),
        c => panic!("the map of a rewritten bin was not rewritten: {c:?}"),
    }
    let m = Table::read(&dir).unwrap();
    assert!(mapped_cols(&m));
    map::same(&m, &t).unwrap();
    assert!(matches!(map::convert(&dir, false).unwrap(), Conv::Fresh));
    // the converter takes the key of the bin before it reads the rows: a bin written again after that leaves a map that is refused, not one that pairs the old rows with the new file
    let json = fs::read(dir.join("xtable.json")).unwrap();
    let key = map::bin_key(&bin).unwrap();
    set_time(9);
    map::write_map_keyed(&dir, &t, &json, key).unwrap();
    expect_refused(&dir, "key taken before the rewrite", "written again");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn converter_from_the_old_files() {
    let built = table(61, 60);
    let dir = tmp("conv");
    built.write_bin(&dir).unwrap();
    assert!(!dir.join(MAP_FILE).exists());
    // without a map the old path serves the table
    let o = Table::read(&dir).unwrap();
    assert!(!o.ticks.is_mapped());
    map::same(&o, &built).unwrap();
    // the converter makes the map; a second run leaves it; `force` rewrites it
    match map::convert(&dir, false).unwrap() {
        Conv::Written(n, why) => assert!(n > 0 && why == "absent", "{n} {why}"),
        c => panic!("{c:?}"),
    }
    assert!(matches!(map::convert(&dir, false).unwrap(), Conv::Fresh));
    assert!(matches!(
        map::convert(&dir, true).unwrap(),
        Conv::Written(_, _)
    ));
    let m = Table::read(&dir).unwrap();
    assert!(mapped_cols(&m));
    map::same(&m, &built).unwrap();
    // `Table::write` after a map exists replaces both; a write that removes the map first never leaves an old one beside a new bin
    let other = table(62, 10);
    other.write_bin(&dir).unwrap();
    assert!(!dir.join(MAP_FILE).exists());
    // the xmap command on a directory and on a batch-like layout, with the row-by-row check
    let d2 = tmp("conv2");
    table(63, 25).write_bin(&d2).unwrap();
    map::run(map::XmOpts {
        tables: vec![dir.clone(), d2.clone()],
        threads: 2,
        force: false,
        check: true,
    })
    .unwrap();
    assert!(d2.join(MAP_FILE).exists() && dir.join(MAP_FILE).exists());
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&d2);
}

#[test]
fn the_layout_print_follows_the_index() {
    // the print is a function of what `LotIdx::build` makes: it is stable between calls and nonzero
    assert_eq!(map::idx_print(), map::idx_print());
    assert_ne!(map::idx_print(), 0);
}

/// TK-1115: `xtable.bin` and `xtable.xm` written as pieces by several workers are, byte for byte, what the sequential writer of before wrote (`body_bytes`, `map_image_ref`), for any piece size.
#[test]
fn the_piece_writer_is_the_sequential_writer() {
    for (seed, nsig) in [(1u64, 0usize), (2, 1), (3, 25), (7, 200), (9, 600)] {
        let t = table(seed, nsig);
        let d = tmp(&format!("pieces-{seed}"));
        fs::create_dir_all(&d).unwrap();
        let want_bin = t.body_bytes();
        for (threads, piece) in [
            (1usize, 1usize << 20),
            (1, 100),
            (3, 100),
            (4, 4096),
            (8, 1),
        ] {
            let cfg = Cfg {
                threads,
                piece,
                par_min: 0,
            };
            t.write_bin_cfg(&d, &cfg).unwrap();
            let got = fs::read(d.join("xtable.bin")).unwrap();
            assert!(
                got == want_bin,
                "seed {seed}, {threads} threads, piece {piece}: xtable.bin differs"
            );
        }
        let json = t.write_bin(&d).unwrap();
        let key = map::bin_key(&d.join("xtable.bin")).unwrap().unwrap();
        let want = map::map_image_ref(&t, &json, key);
        assert!(want.len() >= 512);
        for (threads, piece) in [
            (1usize, 1usize << 20),
            (1, 100),
            (3, 100),
            (4, 4096),
            (8, 1),
        ] {
            let cfg = Cfg {
                threads,
                piece,
                par_min: 0,
            };
            map::write_map_cfg(&d, &t, &json, Some(key), &cfg).unwrap();
            let got = fs::read(d.join(MAP_FILE)).unwrap();
            assert!(got == want, "seed {seed}, {threads} threads, piece {piece}: xtable.xm differs ({} bytes against {})", got.len(), want.len());
        }
        let _ = fs::remove_dir_all(&d);
    }
}
