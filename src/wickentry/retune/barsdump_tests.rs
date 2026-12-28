//! Tests of `--dump-bars` (`barsdump.rs`): the dumped series is the engine's own (the exit bar of a MACD exit is the bar the dump marks), the stretch keys and the file format.

use super::barsdump::{bars_parts, line, series, BarRow, BarsPart, BARS_HEAD, POST_MS, PRE_MS};
use crate::wickentry::engine::Fill;
use crate::wickentry::macd::{
    bar_end, bar_of, each_bar, macd_exit, warm_start, MacdCfg, MacdMode, MacdState, PosIn,
    BUCKET_MS, HOW_MACD, RULE_R, RULE_T,
};
use crate::wickentry::run::TapeWin;
use crate::wickentry::walk::Exit;

const T0: i64 = 1_797_609_000_123;
const TICK: f64 = 0.01;
const LAT: i64 = 4;

fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *s >> 33
}

/// A random-walk tape: gaps of 1..=`gap` ms, steps of -3..=3 ticks around 100.
fn tape(seed: u64, n: usize, gap: u64) -> (Vec<i64>, Vec<f64>) {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(11);
    let (mut t, mut k) = (T0, 10_000i64);
    let (mut ts, mut ps) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for _ in 0..n {
        t += 1 + i64::try_from(lcg(&mut s) % gap).unwrap();
        k += i64::try_from(lcg(&mut s) % 7).unwrap() - 3;
        ts.push(t);
        ps.push(f64::from(i32::try_from(k).unwrap()) * TICK);
    }
    (ts, ps)
}

fn cfg(rule: u8, off: i64) -> MacdCfg {
    MacdCfg {
        mode: MacdMode::Only,
        rule,
        off_ms: off,
        ..MacdCfg::OFF
    }
}

fn pos_in<'a>(t: &'a [i64], p: &'a [f64], ie: usize, sd: f64) -> PosIn<'a> {
    PosIn {
        t,
        p,
        ie,
        entry_p: p[ie],
        sd,
        lat: LAT,
        tick: TICK,
        stop: 0.0,
        arm_t: i64::MIN,
        bm: None,
    }
}

/// The series from the whole tape, one EMA recursion from the first print: the reference the dump must equal after its warm-up.
fn full_series(t: &[i64], p: &[f64], off: i64, c: &MacdCfg) -> Vec<(i64, BarRow)> {
    let mut st = MacdState::new(c.fast, c.slow, c.sig);
    let mut out = Vec::new();
    each_bar(t, p, off, BUCKET_MS, 0, t.len() - 1, |gb, close, _, _| {
        let (macd, signal, hist) = st.push_full(close);
        out.push((
            gb,
            BarRow {
                close,
                macd,
                signal,
                hist,
            },
        ));
        false
    });
    out
}

/// `push_full` is `push` with two more numbers: the histogram bit for bit.
#[test]
fn push_full_gives_the_histogram_of_push() {
    let (t, p) = tape(3, 5_000, 40);
    let c = cfg(RULE_R, 0);
    let (mut a, mut b) = (
        MacdState::new(c.fast, c.slow, c.sig),
        MacdState::new(c.fast, c.slow, c.sig),
    );
    each_bar(&t, &p, 0, BUCKET_MS, 0, t.len() - 1, |_, close, _, _| {
        let h = a.push(close);
        let (m, s, h2) = b.push_full(close);
        assert_eq!(h.to_bits(), h2.to_bits());
        assert_eq!(h.to_bits(), (m - s).to_bits());
        false
    });
}

/// The dumped stretch equals the whole-tape recursion bar for bar (a warm start differs by less than the double's last digits), both bucket grids; the bars are contiguous.
#[test]
fn the_stretch_equals_the_whole_tape_recursion() {
    let (t, p) = tape(5, 60_000, 50);
    for off in [0i64, 125] {
        let c = cfg(RULE_T, off);
        let full = full_series(&t, &p, off, &c);
        let (lo, hi) = (t[40_000], t[46_000]);
        let (bar0, rows) = series(&t, &p, &c, lo, hi).unwrap();
        assert_eq!(bar0, bar_of(lo, off, BUCKET_MS) * BUCKET_MS + off);
        assert_eq!(
            i64::try_from(rows.len()).unwrap(),
            bar_of(hi, off, BUCKET_MS) - bar_of(lo, off, BUCKET_MS) + 1
        );
        let g0 = bar_of(lo, off, BUCKET_MS);
        for (k, r) in rows.iter().enumerate() {
            let gb = g0 + i64::try_from(k).unwrap();
            let (_, f) = full.iter().find(|x| x.0 == gb).unwrap();
            assert_eq!(r.close.to_bits(), f.close.to_bits(), "off {off} bar {gb}");
            for (a, b) in [(r.macd, f.macd), (r.signal, f.signal), (r.hist, f.hist)] {
                assert!(
                    (a - b).abs() <= 1e-12 * (1.0 + b.abs()),
                    "off {off} bar {gb}: {a} {b}"
                );
            }
        }
    }
}

/// The exit of a MACD exit (rule R, a short and a long) is the bar the dump marks: the signal bar is the first bar after the entry's with a red (short) / green (long) histogram in the DUMPED series, the exit print is the first print at or after
/// its end + the delay, and the bars before it carry the other colour.
#[test]
fn the_exit_bar_of_a_macd_exit_is_in_the_dumped_series() {
    let (t, p) = tape(7, 40_000, 120);
    let last = t.len() - 1;
    let (mut checked, mut cases) = (0, 0);
    for off in [0i64, 62] {
        let c = cfg(RULE_R, off);
        for sd in [-1.0f64, 1.0] {
            for ie in [20_000usize, 22_500, 25_000, 27_500, 30_000] {
                let walked = Some(Exit {
                    standing: None,
                    kx: last,
                    kt: last,
                    xp: p[last],
                    how: 3,
                    net: 0.0,
                    mfe: 0.0,
                    mae: 0.0,
                });
                let (x, _) = macd_exit(&pos_in(&t, &p, ie, sd), &c, walked).unwrap();
                cases += 1;
                if x.how != HOW_MACD {
                    continue;
                }
                let (bar0, rows) = series(&t, &p, &c, t[ie], t[x.kx]).unwrap();
                let b0 = bar_of(t[ie], off, BUCKET_MS);
                let first = rows
                    .iter()
                    .enumerate()
                    .find(|(k, r)| {
                        let gb = bar_of(bar0, off, BUCKET_MS) + i64::try_from(*k).unwrap();
                        gb > b0 && sd * r.hist > 0.0
                    })
                    .map(|(k, _)| k)
                    .expect("a signal bar in the dump");
                let sig_bar = bar_of(bar0, off, BUCKET_MS) + i64::try_from(first).unwrap();
                // a short exits on a red bar (hist < 0): `sd * hist > 0` with sd = -1 is hist < 0; a long on a green one
                let e = bar_end(sig_bar, off, BUCKET_MS);
                let m = t.iter().position(|&v| v >= e + LAT).unwrap();
                assert_eq!(x.kx, m, "off {off} sd {sd} ie {ie}");
                checked += 1;
            }
        }
    }
    assert!(
        checked >= 6,
        "{checked} of {cases} cases exit by the signal"
    );
}

fn fill(t_in: i64, t_out: i64) -> Fill {
    Fill {
        rung: 0,
        sd: -1.0,
        ie: 0,
        t_in,
        p_in: 100.0,
        level: 100.0,
        centre: 100.0,
        sigma: 0.0,
        unit: 0.0,
        target: 0.0,
        sec: 0,
        kx: 0,
        t_out,
        p_out: 99.0,
        how: 0,
        net: 1.0,
        mfe: 0.0,
        mae: 0.0,
        nth: 0,
        share: 0.0,
        nsame: 0,
        shape: crate::wickentry::macd::Shape::NONE,
        w: 1.0,
        m_in: f64::NAN,
        parts: 0,
        r: 0.0,
    }
}

/// Two positions of one window run give two stretches: the hull of their lots with `PRE_MS` before and `POST_MS` after; the key and the stop's grace window are carried.
#[test]
fn a_stretch_per_position_spans_its_lots_with_the_margins() {
    let (t, p) = tape(9, 60_000, 50);
    let n = t.len();
    let tw = TapeWin {
        t: t.clone(),
        p: p.clone(),
        i0: 0,
        i1: n,
        tick: TICK,
        mm: Default::default(),
        fill: None,
    };
    let mut c = cfg(RULE_T, 0);
    c.stop.grace_ms = 10_000;
    let lots = [
        (fill(t[30_000], t[30_400]), 1u32),
        (fill(t[30_200], t[31_000]), 1),
        (fill(t[40_000], t[40_100]), 2),
    ];
    let it = lots.iter().map(|(f, pos)| (f, pos));
    let parts = bars_parts(it, &tw, &c, (2, 7, 123));
    assert_eq!(parts.len(), 2);
    let a = &parts[0];
    assert_eq!(
        (a.job, a.coin, a.pos, a.win_d, a.grace_ms),
        (2, 7, 1, 123, 10_000)
    );
    assert_eq!((a.fast, a.slow, a.sig, a.off_ms), (2, 39, 15, 0));
    let (lo, hi) = (t[30_000] - PRE_MS, t[31_000] + POST_MS);
    assert_eq!(a.bar0_ms, bar_of(lo, 0, BUCKET_MS) * BUCKET_MS);
    assert_eq!(
        i64::try_from(a.rows.len()).unwrap(),
        bar_of(hi, 0, BUCKET_MS) - bar_of(lo, 0, BUCKET_MS) + 1
    );
    assert_eq!(parts[1].pos, 2);
}

/// The warm-up of a stretch near the start of the tape is cut at the tape's first print, and a stretch beyond the tape is empty.
#[test]
fn a_stretch_outside_the_tape_is_none() {
    let (t, p) = tape(11, 2_000, 30);
    let c = cfg(RULE_R, 0);
    assert!(series(
        &t,
        &p,
        &c,
        t[t.len() - 1] + 10_000_000,
        t[t.len() - 1] + 10_100_000
    )
    .is_none());
    let k0 = warm_start(&t, bar_of(t[100], 0, BUCKET_MS), &c);
    assert_eq!(k0, 0);
    let (_, rows) = series(&t, &p, &c, t[100], t[400]).unwrap();
    assert!(!rows.is_empty());
}

/// The file: the header and a line have the same number of columns; the lists have `n` numbers; the numbers read back.
#[test]
fn a_bars_line_has_the_columns_of_its_head_and_n_numbers() {
    let rows: Vec<BarRow> = (0..5)
        .map(|k| BarRow {
            close: 1.5 + f64::from(k),
            macd: 0.001 * f64::from(k),
            signal: -0.002 * f64::from(k),
            hist: 1.23456789e-5 * f64::from(k + 1),
        })
        .collect();
    let b = BarsPart {
        job: 0,
        coin: 0,
        pos: 3,
        win_d: 99,
        bar0_ms: 1_000,
        fast: 6,
        slow: 52,
        sig: 21,
        off_ms: 0,
        grace_ms: 0,
        rows,
    };
    let mut s = String::from(BARS_HEAD);
    line("0\t0\ta\t1\tAAAUSDT\t3", &b, &mut s);
    let ls: Vec<&str> = s.lines().collect();
    assert_eq!(ls.len(), 2);
    let (h, l): (Vec<&str>, Vec<&str>) = (ls[0].split('\t').collect(), ls[1].split('\t').collect());
    assert_eq!(h.len(), l.len());
    assert_eq!(
        (l[6], l[7], l[8], l[9], l[10], l[11]),
        ("99", "1000", "5", "6", "52", "21")
    );
    for c in &l[14..18] {
        assert_eq!(c.split(',').count(), 5);
    }
    let hist: Vec<f64> = l[17].split(',').map(|x| x.parse().unwrap()).collect();
    assert!((hist[4] - 5.0 * 1.23456789e-5).abs() < 1e-11);
    assert_eq!(l[14], "1.5,2.5,3.5,4.5,5.5");
}

/// `write_dump` with `--dump-bars`: `bars.tsv` has one line per stretch, the `ep` of the position the stretch belongs to, and nothing without the flag.
#[test]
fn write_dump_writes_a_stretch_under_the_ep_of_its_position() {
    use super::driver::{parse_blocks, write_dump, CpData, DumpLot, RunArgs};
    use crate::wickentry::run::parse_base;
    let cells = vec![(
        7u32,
        "r3:0.33:0:1:0;np=1".to_string(),
        parse_base("r3:0.33:0:1:0;np=1").unwrap(),
    )];
    let plan = super::driver::plan_cells(&cells).unwrap();
    let out = std::env::temp_dir().join(format!("alpha-barsdump-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let args = RunArgs {
        stage: "t".to_string(),
        cells: out.join("none.tsv"),
        ctx_root: out.clone(),
        blocks: parse_blocks("a:2026-10-01:2026-10-01").unwrap(),
        phases: vec![0],
        threads: 1,
        d0: 10_000.0,
        out: out.clone(),
        root: None,
        only: Vec::new(),
        pilot: false,
        marks: true,
        timeout_s: None,
        dump_pos: false,
        dump_fills: true,
        no_overlays: true,
        coin_ban: None,
        dump_bars: true,
        lot_drop: None,
        mark_rows: Vec::new(),
        crossed_first_pass: false,
    };
    let t0 = args.blocks[0].t_lo() + 1_000;
    let mut g = CpData::default();
    for (pos, t_in, t_out) in [(2u32, t0 + 50_000, t0 + 60_000), (1, t0, t0 + 7_000)] {
        g.fd.push(DumpLot {
            coin: 0,
            job: 0,
            pos,
            win_d: t0 - 500,
            f: fill(t_in, t_out),
            touch: None,
        });
        g.fb.push(BarsPart {
            job: 0,
            coin: 0,
            pos,
            win_d: t0 - 500,
            bar0_ms: t_in - 60_000,
            fast: 2,
            slow: 39,
            sig: 15,
            off_ms: 0,
            grace_ms: 0,
            rows: vec![
                BarRow {
                    close: 1.0,
                    macd: 0.0,
                    signal: 0.0,
                    hist: 0.0,
                };
                3
            ],
        });
    }
    let mut cps = vec![g];
    write_dump(&args, &plan, &mut cps, &["AAAUSDT".to_string()]).unwrap();
    let b = std::fs::read_to_string(out.join("bars.tsv")).unwrap();
    let ls: Vec<Vec<&str>> = b.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    assert_eq!(ls.len(), 2, "{b}");
    // the position that opens first (pos 1) is ep 1
    assert_eq!(
        (ls[0][3], ls[0][4], ls[0][5], ls[0][8]),
        ("1", "AAAUSDT", "1", "3")
    );
    assert_eq!((ls[1][3], ls[1][5]), ("2", "2"));
    let _ = std::fs::remove_dir_all(&out);
}
