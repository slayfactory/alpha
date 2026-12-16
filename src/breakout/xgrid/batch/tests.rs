//! TK-1108 part B: the batch assembly against a plain single-table assembly on synthetic rows (masks, engine order, level ids, offsets, classes, the disk round trip). The parity of
//! the real builder (`table::build` per row) against `table::build` per config is the in-process check `P42_XBATCH_CHECK` on real windows (`tools/p42/tk1108/batch_bench.sh`).

use super::*;
use crate::breakout::xgrid::table::{Fnd, Lot, XTick, F_OWNED};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn tsig(ms: i64, sym: u16, level: u32, own: bool, zone: i64) -> TSig {
    TSig {
        ms,
        sym,
        level,
        dist: (ms % 5) as u32,
        t: (ms / 60_000) as u32,
        day: (ms / 86_400_000) as u16,
        idx: (ms % 1000) as u32,
        lp: -(1_000_000 + i64::from(level)),
        far: -(1_000_000 + i64::from(level)),
        ws: false,
        nxt: 0,
        lx: 0,
        zone,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: SwTag {
            own,
            ..SwTag::default()
        },
        deep: 0,
    }
}

/// What «the engine» makes of a signal, deterministic in the signal: class by ms / level, lots with ticks and funding. The single-table row (`dropped = false`) or the dropped form.
fn row_table(sg: &TSig, dropped: bool) -> Table {
    let class = ((sg.ms / 7 + i64::from(sg.level)) % 5) as u8;
    let mut t = Table::default();
    let flags_own = if sg.sw.own { F_OWNKEY } else { 0 };
    if dropped {
        t.sigs.push(Sig {
            sig_ms: sg.ms,
            lp: sg.lp,
            ref_net: f64::NAN,
            level: sg.level,
            lot_lo: u32::MAX,
            sym: sg.sym,
            flags: flags_own | F_DROPPED | if class < 3 { F_WOULD } else { 0 },
            ..Sig::default()
        });
        return t;
    }
    match class {
        3 => t.meta.n_entry_rej = 1,
        4 => t.meta.n_units_bad = 1,
        _ => {
            let m = sg.ms;
            t.sigs.push(Sig {
                sig_ms: sg.ms,
                lp: sg.lp,
                unit_tp: 3,
                unit_tr: 4,
                ref_net: m as f64 * 0.25,
                ref_exit_ms: m + 99,
                level: sg.level,
                lot_lo: 0,
                kid: 0,
                ent_day: (m / 86_400_000) as i32,
                sym: sg.sym,
                flags: flags_own | if m % 3 == 0 { F_OWNED } else { 0 },
                ref_kind: 2,
            });
            t.meta.n_ref_mismatch_entry = usize::from(m % 11 == 0);
            let mut ticks_at = 0u32;
            let mut fund_at = 0u32;
            for k in 0..2 {
                let present = k == 0 || m % 2 == 0;
                if !present {
                    t.lots.push(Lot::default());
                    continue;
                }
                let (nt, nf) = (1 + (m % (3 + k)) as u32, (m % (2 + k)) as u32);
                for q in 0..nt {
                    t.ticks.push(XTick {
                        seq: q,
                        kind: 1,
                        ms: m + i64::from(q),
                        p: -(m + 5),
                        xseq: q,
                        xms: m + 7,
                        xp: -(m + 6),
                    });
                }
                for q in 0..nf {
                    t.fund.push(Fnd {
                        ms: m + i64::from(q) * 60_000,
                        rate_e8: 5,
                        mark: 6,
                    });
                }
                t.lots.push(Lot {
                    present: 1,
                    eod: u8::from(m % 5 != 0),
                    entry_ms: m + 1,
                    p0: -(m + 3),
                    e: -(m + 4),
                    trig_ms: m + 1,
                    last_ms: m + 50,
                    last_p: -(m + 9),
                    tick_lo: ticks_at,
                    tick_hi: ticks_at + nt,
                    fund_lo: fund_at,
                    fund_hi: fund_at + nf,
                    ..Lot::default()
                });
                ticks_at += nt;
                fund_at += nf;
            }
        }
    }
    t
}

/// The plain single table of one config, written out by hand (no `append_row`, no masks): what `table::build` does with the row tables.
fn single(tmpl: &Meta, id: &str, stream: &[TSig], skip: Option<&HashSet<(u16, i64)>>) -> Table {
    let mut t = Table {
        meta: tmpl.clone(),
        ..Table::default()
    };
    t.meta.entry_line = id.into();
    t.meta.params_debug = format!("params of {id}");
    let mut kids: HashMap<(u16, u32, bool), u32> = HashMap::new();
    for sg in stream {
        let nk = kids.len() as u32;
        let kid = *kids.entry((sg.sym, sg.level, sg.sw.own)).or_insert(nk);
        let dropped = skip.is_some_and(|k| k.contains(&(sg.sym, sg.ms)));
        let rt = row_table(sg, dropped);
        if dropped {
            let mut s = rt.sigs[0].clone();
            s.kid = kid;
            t.sigs.push(s);
            t.meta.n_dropped += 1;
            continue;
        }
        if rt.sigs.is_empty() {
            t.meta.n_entry_rej += rt.meta.n_entry_rej;
            t.meta.n_units_bad += rt.meta.n_units_bad;
            continue;
        }
        t.meta.n_ref_mismatch_entry += rt.meta.n_ref_mismatch_entry;
        let mut s = rt.sigs[0].clone();
        s.kid = kid;
        s.lot_lo = t.lots.len() as u32;
        t.sigs.push(s);
        for l in &rt.lots {
            let mut l = l.clone();
            if l.present != 0 {
                let tl = t.ticks.len() as u32;
                t.ticks
                    .extend_from_slice(&rt.ticks[l.tick_lo as usize..l.tick_hi as usize]);
                (l.tick_lo, l.tick_hi) = (tl, t.ticks.len() as u32);
                let fl = t.fund.len() as u32;
                t.fund
                    .extend_from_slice(&rt.fund[l.fund_lo as usize..l.fund_hi as usize]);
                (l.fund_lo, l.fund_hi) = (fl, t.fund.len() as u32);
            }
            t.lots.push(l);
        }
    }
    t.meta.n_at_horizon = t
        .lots
        .iter()
        .filter(|l| l.present != 0 && l.eod == 0)
        .count();
    t
}

struct World {
    ids: Vec<String>,
    params: Vec<Params>,
    streams: Vec<Vec<TSig>>,
    skips: Vec<Option<HashSet<(u16, i64)>>>,
}

/// `n` configs over a universe of signals: each takes a random subset (in the engine order, the same signal in many configs; some pairs differ only by `zone`), a random skip set or none.
fn world(rng: &mut Rng, n: usize) -> World {
    let mut uni: Vec<TSig> = Vec::new();
    for k in 0..120 {
        let ms = 1_000_000 + (rng.below(4000) as i64) * 1000 + k;
        let (sym, level) = (rng.below(4) as u16, 1 + rng.below(6) as u32);
        uni.push(tsig(ms, sym, level, rng.below(5) == 0, 100));
        if rng.below(4) == 0 {
            uni.push(tsig(ms, sym, level, false, 200));
        }
    }
    let mut w = World {
        ids: Vec::new(),
        params: Vec::new(),
        streams: Vec::new(),
        skips: Vec::new(),
    };
    for i in 0..n {
        let mut s: Vec<TSig> = uni
            .iter()
            .filter(|_| rng.below(100) < 30 + (i as u64 * 7) % 60)
            .copied()
            .collect();
        // the engine's order and no repeated (sym, ms) per stream — as the signals of one phase 1 are
        s.sort_unstable_by_key(|x| (x.ms, x.lx == 0, x.dist, x.sym, x.level));
        s.dedup_by_key(|x| (x.sym, x.ms));
        let skip = (rng.below(3) != 0).then(|| {
            s.iter()
                .filter(|_| rng.below(4) == 0)
                .map(|x| (x.sym, x.ms))
                .collect::<HashSet<_>>()
        });
        w.ids.push(format!("cfg{i}"));
        w.params.push(Params::base());
        w.streams.push(s);
        w.skips.push(skip);
    }
    w
}

fn batch_of(w: &World, tmpl: &Meta) -> Batch {
    batch_cfg(w, tmpl, (1, 1 << 16))
}

/// The batch with the union table assembled on `threads` threads from `par_min` ticks (`Batch::from_built_cfg`).
fn batch_cfg(w: &World, tmpl: &Meta, par: (usize, usize)) -> Batch {
    let cfgs: Vec<CfgIn> = (0..w.ids.len())
        .map(|i| CfgIn {
            id: &w.ids[i],
            p: &w.params[i],
            sigs: &w.streams[i],
            skip: w.skips[i].as_ref(),
        })
        .collect();
    let pl = plan(&cfgs).unwrap();
    let built: Vec<Table> = (0..pl.rows.len())
        .map(|r| row_table(&pl.rows[r], !pl.walk[r]))
        .collect();
    let metas: Vec<CfgMeta> = w
        .ids
        .iter()
        .map(|id| CfgMeta {
            id: id.clone(),
            params_debug: format!("params of {id}"),
            ..CfgMeta::default()
        })
        .collect();
    Batch::from_built_cfg(tmpl.clone(), metas, &pl, built, par).unwrap()
}

fn bytes_of(t: &Table, tag: &str) -> (Vec<u8>, Vec<u8>) {
    let dir = std::env::temp_dir().join(format!("xgb-{}-{tag}", std::process::id()));
    t.write(&dir).unwrap();
    let r = (
        fs::read(dir.join("xtable.bin")).unwrap(),
        fs::read(dir.join("xtable.json")).unwrap(),
    );
    let _ = fs::remove_dir_all(&dir);
    r
}

fn all_equal(w: &World, b: &Batch, tmpl: &Meta, tag: &str) {
    for i in 0..w.ids.len() {
        let want = single(tmpl, &w.ids[i], &w.streams[i], w.skips[i].as_ref());
        let got = b.view(i).unwrap();
        let (wb, wj) = bytes_of(&want, &format!("{tag}-w{i}"));
        let (gb, gj) = bytes_of(&got, &format!("{tag}-g{i}"));
        assert!(
            wb == gb,
            "{tag} config {i}: xtable.bin differs: {:?}",
            first_diff(&wb, &gb)
        );
        assert!(wj == gj, "{tag} config {i}: xtable.json differs");
    }
}

/// TK-1115: the union table assembled on several threads is, byte for byte, the one assembled on one (the rows' ticks copied by runs of rows into their own parts of the array).
#[test]
fn parallel_union_is_the_serial_union() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let tmpl = Meta {
        window: "tw".into(),
        format: "xgrid-table v1".into(),
        ..Meta::default()
    };
    for round in 0..5 {
        let w = world(&mut rng, 1 + round * 3);
        let serial = batch_cfg(&w, &tmpl, (1, usize::MAX));
        assert!(!serial.sup.ticks.is_empty(), "the world has ticks");
        let (sb, sj) = bytes_of(&serial.sup, &format!("pu{round}-s"));
        for threads in [2usize, 3, 5, 8, 16] {
            let par = batch_cfg(&w, &tmpl, (threads, 0));
            assert_eq!(
                serial.cls, par.cls,
                "round {round}, {threads} threads: classes"
            );
            let (pb, pj) = bytes_of(&par.sup, &format!("pu{round}-p{threads}"));
            assert!(
                sb == pb,
                "round {round}, {threads} threads: xtable.bin differs: {:?}",
                first_diff(&sb, &pb)
            );
            assert!(
                sj == pj,
                "round {round}, {threads} threads: xtable.json differs"
            );
        }
        all_equal(
            &w,
            &batch_cfg(&w, &tmpl, (4, 0)),
            &tmpl,
            &format!("pu{round}"),
        );
    }
}

#[test]
fn view_equals_the_single_table() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let tmpl = Meta {
        window: "tw".into(),
        format: "xgrid-table v1".into(),
        ..Meta::default()
    };
    for round in 0..6 {
        let w = world(&mut rng, 1 + round * 3);
        let b = batch_of(&w, &tmpl);
        assert!(b.n_rows() > 0);
        all_equal(&w, &b, &tmpl, &format!("r{round}"));
        // counters of the config meta are the counters of its table
        for i in 0..w.ids.len() {
            let t = b.view(i).unwrap();
            assert_eq!(
                (
                    b.cfgs[i].n_dropped,
                    b.cfgs[i].n_entry_rej,
                    b.cfgs[i].n_units_bad,
                    b.cfgs[i].n_ref_mismatch_entry
                ),
                (
                    t.meta.n_dropped,
                    t.meta.n_entry_rej,
                    t.meta.n_units_bad,
                    t.meta.n_ref_mismatch_entry
                )
            );
            assert_eq!(b.cfgs[i].n_stream, w.streams[i].len());
        }
    }
}

#[test]
fn more_than_64_configs_use_two_mask_words() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let tmpl = Meta::default();
    let w = world(&mut rng, 70);
    let b = batch_of(&w, &tmpl);
    assert_eq!(b.words, 2);
    all_equal(&w, &b, &tmpl, "w70");
}

#[test]
fn disk_round_trip_keeps_every_view() {
    let mut rng = Rng(0xdead_beef_1234_5678);
    let tmpl = Meta {
        window: "rt".into(),
        ..Meta::default()
    };
    let w = world(&mut rng, 9);
    let b = batch_of(&w, &tmpl);
    let dir = std::env::temp_dir().join(format!("xgb-rt-{}", std::process::id()));
    b.write(&dir).unwrap();
    let r = Batch::read(&dir).unwrap();
    assert_eq!(
        (r.words, r.cls.len(), r.cfgs.len()),
        (b.words, b.cls.len(), b.cfgs.len())
    );
    all_equal(&w, &r, &tmpl, "rt");
    // the drop-in reader of the evaluator: a batch directory gives the table of the id, a single table directory the table
    let t = read_table(&dir, "cfg4").unwrap();
    assert_eq!(bytes_of(&t, "rd").0, bytes_of(&b.view(4).unwrap(), "rd2").0);
    assert_eq!(
        t.idx.len(),
        t.lots.len(),
        "the lot index is derived as Table::read does"
    );
    assert!(read_table(&dir, "nope").is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_stream_out_of_the_engine_order_or_with_a_repeat_is_refused() {
    let p = Params::base();
    let a = [tsig(10, 0, 1, false, 1), tsig(20, 0, 2, false, 1)];
    let rev = [a[1], a[0]];
    let rep = [a[0], a[0]];
    let c = |id, sigs| CfgIn {
        id,
        p: &p,
        sigs,
        skip: None,
    };
    let msg = |r: Result<Plan>| r.err().map(|e| e.to_string()).unwrap_or_default();
    let m = msg(plan(&[c("a", &a), c("b", &rev)]));
    assert!(
        m.contains("config b") && m.contains("union order"),
        "reversed stream: {m}"
    );
    let m = msg(plan(&[c("r", &rep)]));
    assert!(m.contains("config r"), "repeated signal: {m}");
    let m = msg(plan(&[c("x", &a), c("x", &a)]));
    assert!(m.contains("twice"), "duplicate id: {m}");
}

#[test]
fn configs_that_differ_outside_the_entry_keys_are_refused() {
    let p0 = Params::base();
    let mut p1 = p0.clone();
    p1.sig.nc24 += 1;
    p1.filt.name = "s0004".into();
    let mut p2 = p0.clone();
    p2.exit.slip_bps += 1;
    let c = |id, p| CfgIn {
        id,
        p,
        sigs: &[],
        skip: None,
    };
    assert!(
        compatible(&[c("a", &p0), c("b", &p1)]).is_ok(),
        "signal keys and the filter may differ"
    );
    let m = compatible(&[c("a", &p0), c("c", &p2)])
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(m.contains("config c"), "slippage is a table-level key: {m}");
}

#[test]
fn equal_content_is_one_row_and_a_different_zone_is_another() {
    let a = tsig(10, 1, 3, false, 100);
    let b = tsig(10, 1, 3, false, 200);
    assert!(key_of(&a, false) == key_of(&a, false));
    assert!(key_of(&a, false) != key_of(&b, false));
    // the engine's sort key decides the order first: an earlier ms goes first whatever the rest
    let c = tsig(9, 2, 9, true, 999);
    assert!(key_of(&c, false) < key_of(&a, false));
}

#[test]
fn fields_the_signal_cache_does_not_store_do_not_split_a_row() {
    // the same signal read from the cache (no ladder levels, no deepest pivot) and computed fresh
    let a = tsig(10, 1, 3, false, 100);
    let mut f = a;
    f.lv = [5, 6, 7, 0, 0, 0, 0, 0];
    f.lv_n = 3;
    f.deep = -77;
    f.pa = 9;
    assert!(
        key_of(&a, false) == key_of(&f, false),
        "ignored without lvs"
    );
    assert!(
        key_of(&a, true) != key_of(&f, true),
        "the levels count with lvs"
    );
    // content that the table does read still splits
    let mut g = a;
    g.idx += 1;
    assert!(key_of(&a, false) != key_of(&g, false));
}

/// TK-1115 part LS: the row cache's payload of a built row (the counters and the bytes of `xtable.bin`) reads back as the same table, the dropped form too; a short or empty payload is no table.
#[test]
fn a_row_cache_payload_round_trips_the_one_row_table() {
    let sg = tsig(5_000_000, 3, 7, false, 11);
    let mut t = row_table(&sg, false);
    t.meta.n_ref_mismatch_entry = 1;
    t.meta.n_at_horizon = 2;
    let b = encode_row(&t);
    let u = decode_row(&b).expect("a payload of an encoded row");
    assert_eq!(u.body_bytes(), t.body_bytes());
    assert_eq!(
        (
            u.meta.n_ref_mismatch_entry,
            u.meta.n_at_horizon,
            u.meta.n_units_bad,
            u.meta.n_entry_rej,
            u.meta.n_dropped
        ),
        (1, 2, 0, 0, 0)
    );
    assert_eq!(encode_row(&u), b, "encode(decode(x)) = x");
    assert!(decode_row(&b[..30]).is_none() && decode_row(&[]).is_none());
    let d = row_table(&sg, true);
    let dd = decode_row(&encode_row(&d)).expect("the dropped form");
    assert_eq!(dd.body_bytes(), d.body_bytes());
}
