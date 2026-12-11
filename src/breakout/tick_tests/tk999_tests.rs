//! TK-999 (`sk`, `skf`, `sre`): the stuck-position exit on a busy coin — end to end over a synthetic tape with quantities (short, level 99.7, entry 100.0, 1 NATR = 0.5),
//! lot 2 following lot 1, the re-entry through `run_tick`, the keys, and «off = the old trade».

use super::*;
use crate::breakout::fingerprint::{exit_text, fingerprint};
use crate::breakout::memo::MoveMemo;
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::store::DayTrades;
use crate::breakout::tick::{sim_fill_mem, LevelCtx, SkCtx, TickResult};

/// The day of the tape and the fill second inside it; the fill is at 250 ms of the second.
const DAY: usize = 20;
const KE: i64 = 40_000;
const BASE: i64 = DAY as i64 * DAY_MS;

type Row = (i64, f64, bool, u64);

/// `ms` in the day of second `s` of the day plus `off` ms.
fn at(s: i64, off: i64) -> i64 {
    s * 1000 + off
}

struct QtySrc {
    days: HashMap<usize, Arc<DayTrades>>,
    memo: Option<MoveMemo>,
}

impl TradeSrc for QtySrc {
    fn day(&self, _: &str, d: usize) -> Option<Arc<Vec<Tick>>> {
        self.days.get(&d).map(|x| Arc::new(x.ticks.clone()))
    }

    fn qty_day(&self, _: &str, d: usize) -> Option<Arc<DayTrades>> {
        self.days.get(&d).cloned()
    }

    fn move_memo(&self) -> Option<&MoveMemo> {
        self.memo.as_ref()
    }
}

fn src_of(rows: &[Row], memo: Option<MoveMemo>) -> QtySrc {
    let day = DayTrades {
        ticks: rows
            .iter()
            .map(|&(ms, p, bm, _)| Tick::new(px(p), ms as u32, bm))
            .collect(),
        qty: rows.iter().map(|r| r.3).collect(),
        qty_dec: 1,
        ..DayTrades::default()
    };
    QtySrc {
        days: HashMap::from([(DAY, Arc::new(day))]),
        memo,
    }
}

/// The quiet price path of a stuck short: 30 min of one sell a second (1.0 coin at 100), the fill trade, then `win` sells a second for the 60 bars (price 100.0).
fn base_rows(window_qty: u64) -> Vec<Row> {
    let mut v: Vec<Row> = (KE - 1800..KE)
        .map(|s| (at(s, 500), 100.0, true, 10))
        .collect();
    v.push((at(KE, 250), 100.0, true, 10));
    v.extend((KE + 1..=KE + 60).map(|s| (at(s, 500), 100.0, true, window_qty)));
    v
}

/// Replaces the trades of second `s` by `rows` (ms offsets inside the second).
fn with_second(mut v: Vec<Row>, s: i64, rows: &[(i64, f64)]) -> Vec<Row> {
    v.retain(|r| r.0 / 1000 != s);
    v.extend(rows.iter().map(|&(off, p)| (at(s, off), p, true, 20)));
    v.sort_by_key(|r| r.0);
    v
}

/// Adds the decision trade (the first at or after tau) and one more after it.
fn with_decision(mut v: Vec<Row>, ms: i64, price: f64) -> Vec<Row> {
    v.push((ms, price, true, 10));
    v.push((ms + 5_000, price, true, 10));
    v.sort_by_key(|r| r.0);
    v
}

fn lc_short() -> LevelCtx {
    LevelCtx {
        lp: -px(99.7),
        far: -px(99.9),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
    }
}

fn ex_sk(skf: u8) -> ExitCfg {
    let mut ex = ex_test();
    ex.sk = 60;
    ex.skf = skf;
    ex
}

fn entry_ms() -> i64 {
    BASE + at(KE, 250)
}

/// Lot 1 of the short at 100.0 filled at the fill second.
fn lot1(src: &QtySrc, ex: &ExitCfg) -> TickOut {
    sim_fill_mem(
        src,
        "T",
        entry_ms(),
        -px(100.0),
        Side::Short,
        NATR.into(),
        ex,
        lc_short(),
        NOTIONAL_U,
        0,
        None,
    )
}

/// The decision trade: the first at or after tau = (KE + 61) · 1000.
const TAU: i64 = (KE + 61) * 1000;

fn decided(out: &TickOut, ms: i64) {
    assert_eq!(
        (out.kind, out.exit_ms),
        (ExitKind::StuckBusy, BASE + ms),
        "{out:?}"
    );
    assert_eq!(out.kind.name(), "sb");
    assert_eq!(
        out.legs.last().map(|l| l.px),
        Some(px(100.0)),
        "the engine fills at the decision trade's price"
    );
}

fn not_exited(out: &TickOut) {
    assert_eq!(out.kind, ExitKind::Forced, "{out:?}");
}

#[test]
fn a_stuck_busy_short_exits_at_the_first_trade_at_or_after_tau() {
    let rows = with_decision(base_rows(20), TAU + 100, 100.0);
    let out = lot1(&src_of(&rows, None), &ex_sk(1));
    decided(&out, TAU + 100);
    // a trade exactly at tau decides
    let rows = with_decision(base_rows(20), TAU, 100.0);
    decided(&lot1(&src_of(&rows, None), &ex_sk(1)), TAU);
    // the last trade of the window is 1 ms before tau: it is not the decision
    let rows = with_decision(base_rows(20), TAU + 5, 100.0);
    let mut rows2 = rows.clone();
    rows2.push((TAU - 1, 100.0, true, 10));
    rows2.sort_by_key(|r| r.0);
    decided(&lot1(&src_of(&rows2, None), &ex_sk(1)), TAU + 5);
    // the rule is off by default: the same tape, the same lot
    let off = lot1(&src_of(&rows, None), &ex_test());
    not_exited(&off);
}

#[test]
fn a_quiet_coin_does_not_exit_but_the_state_alone_twin_does() {
    let rows = with_decision(base_rows(5), TAU + 100, 100.0); // 0.5 coin a second against 1.0 in the history
    let quiet = lot1(&src_of(&rows, None), &ex_sk(1));
    not_exited(&quiet);
    // skf = 0: the state alone — exits
    decided(&lot1(&src_of(&rows, None), &ex_sk(0)), TAU + 100);
}

#[test]
fn the_busy_line_is_at_the_median_inclusive() {
    // the window at 1.0 coin a second = every history window: X = median → busy
    let rows = with_decision(base_rows(10), TAU + 100, 100.0);
    decided(&lot1(&src_of(&rows, None), &ex_sk(1)), TAU + 100);
    let rows = with_decision(base_rows(9), TAU + 100, 100.0);
    not_exited(&lot1(&src_of(&rows, None), &ex_sk(1)));
}

#[test]
fn a_buyer_flow_does_not_make_a_short_busy() {
    // the window's trades are buyer-aggressor ones (bm = false): X = 0
    let mut rows = base_rows(20);
    for r in rows.iter_mut().filter(|r| r.0 > at(KE, 999)) {
        r.2 = false;
    }
    let rows = with_decision(rows, TAU + 100, 100.0);
    not_exited(&lot1(&src_of(&rows, None), &ex_sk(1)));
}

#[test]
fn a_bar_that_closes_ten_bps_our_way_before_tau_does_not_exit() {
    // the close of second KE + 30 is 99.85 (15 bps in our favour; the take at 99.5 is not touched)
    let rows = with_second(base_rows(20), KE + 30, &[(500, 99.85)]);
    let rows = with_decision(rows, TAU + 100, 100.0);
    not_exited(&lot1(&src_of(&rows, None), &ex_sk(1)));
    // the same dip inside a second that closes back at the entry is not a close
    let rows = with_second(base_rows(20), KE + 30, &[(300, 99.85), (700, 100.0)]);
    let rows = with_decision(rows, TAU + 100, 100.0);
    decided(&lot1(&src_of(&rows, None), &ex_sk(1)), TAU + 100);
    // exactly 10 bps (99.9) breaks the state, 9.9 bps (99.901) does not
    let rows = with_decision(
        with_second(base_rows(20), KE + 30, &[(500, 99.9)]),
        TAU + 100,
        100.0,
    );
    not_exited(&lot1(&src_of(&rows, None), &ex_sk(1)));
    let rows = with_decision(
        with_second(base_rows(20), KE + 30, &[(500, 99.901)]),
        TAU + 100,
        100.0,
    );
    decided(&lot1(&src_of(&rows, None), &ex_sk(1)), TAU + 100);
}

#[test]
fn an_empty_stretch_carries_the_last_close_forward() {
    // the last trade before a silence of 40 s closes 15 bps our way: the carried close breaks the state, the late trade does not rescue it
    let mut rows = base_rows(20);
    rows.retain(|r| !(r.0 / 1000 > KE + 10 && r.0 / 1000 <= KE + 60));
    let rows = with_second(rows, KE + 10, &[(500, 99.85)]);
    let rows = with_decision(rows, at(KE + 75, 0), 100.0);
    not_exited(&lot1(&src_of(&rows, None), &ex_sk(0)));
    // a silence after a quiet close: the decision is the first trade whenever it comes
    let mut rows = base_rows(20);
    rows.retain(|r| !(r.0 / 1000 > KE + 10 && r.0 / 1000 <= KE + 60));
    let rows = with_decision(rows, at(KE + 75, 0), 100.0);
    decided(&lot1(&src_of(&rows, None), &ex_sk(0)), at(KE + 75, 0));
}

#[test]
fn a_level_touched_before_tau_does_not_exit() {
    // a trade at 99.6 (through the level 99.7) in second KE + 20, the second closes back at 100.0
    let rows = with_second(base_rows(20), KE + 20, &[(300, 99.6), (700, 100.0)]);
    let rows = with_decision(rows, TAU + 100, 100.0);
    not_exited(&lot1(&src_of(&rows, None), &ex_sk(1)));
}

#[test]
fn a_last_bar_under_the_entry_does_not_exit() {
    // the last bar closes at 99.95: 5 bps in our favour (not a 10 bps close) but under the entry
    let rows = with_second(base_rows(20), KE + 60, &[(500, 99.95)]);
    let rows = with_decision(rows, TAU + 100, 100.0);
    not_exited(&lot1(&src_of(&rows, None), &ex_sk(1)));
    // at the entry — exits; above it (against us) — exits
    for last in [100.0, 100.3] {
        let rows = with_second(base_rows(20), KE + 60, &[(500, last)]);
        let rows = with_decision(rows, TAU + 100, 100.0);
        decided(&lot1(&src_of(&rows, None), &ex_sk(1)), TAU + 100);
    }
}

#[test]
fn a_lot_without_a_quantity_block_never_fires_under_the_flag_but_does_under_the_twin() {
    struct Plain(QtySrc);
    impl TradeSrc for Plain {
        fn day(&self, s: &str, d: usize) -> Option<Arc<Vec<Tick>>> {
            self.0.day(s, d)
        }
    }
    let rows = with_decision(base_rows(20), TAU + 100, 100.0);
    let plain = Plain(src_of(&rows, None));
    let go = |ex: &ExitCfg| {
        sim_fill_mem(
            &plain,
            "T",
            entry_ms(),
            -px(100.0),
            Side::Short,
            NATR.into(),
            ex,
            lc_short(),
            NOTIONAL_U,
            0,
            None,
        )
    };
    not_exited(&go(&ex_sk(1)));
    assert_eq!(go(&ex_sk(0)).kind, ExitKind::StuckBusy);
}

/// Lot 2 of the same position: a second entry at 100.05 at `fill_ms` (ms of the day), following lot 1.
fn lot2(src: &QtySrc, ex: &ExitCfg, fill_ms: i64) -> TickOut {
    let lc = LevelCtx {
        lot2: true,
        sk: SkCtx {
            follow: Some((entry_ms(), -px(100.0))),
            ..SkCtx::default()
        },
        ..lc_short()
    };
    sim_fill_mem(
        src,
        "T",
        BASE + fill_ms,
        -px(100.05),
        Side::Short,
        NATR.into(),
        ex,
        lc,
        NOTIONAL_U,
        0,
        None,
    )
}

#[test]
fn lot_2_open_at_tau_exits_at_the_same_trade_as_lot_1() {
    let rows = with_decision(base_rows(20), TAU + 100, 100.0);
    let src = src_of(&rows, None);
    let ex = ex_sk(1);
    decided(&lot1(&src, &ex), TAU + 100);
    // lot 2 filled at 20 s: the busy flag, the clock and the entry price are lot 1's
    let l2 = lot2(&src, &ex, at(KE + 20, 700));
    decided_at_price(&l2, TAU + 100, 100.0);
    // a lot 2 filled after tau never evaluates the rule
    let late = lot2(&src, &ex, at(KE + 62, 0));
    not_exited(&late);
}

fn decided_at_price(out: &TickOut, ms: i64, price: f64) {
    assert_eq!(
        (out.kind, out.exit_ms),
        (ExitKind::StuckBusy, BASE + ms),
        "{out:?}"
    );
    assert_eq!(out.legs.last().map(|l| l.px), Some(px(price)));
}

#[test]
fn lot_2_filled_after_a_ten_bps_close_or_a_touch_of_lot_1_does_not_exit() {
    let ex = ex_sk(1);
    // a 15 bps close in second KE + 5, lot 2 fills at KE + 20: the state of the position is already broken
    let rows = with_decision(
        with_second(base_rows(20), KE + 5, &[(500, 99.85)]),
        TAU + 100,
        100.0,
    );
    let src = src_of(&rows, None);
    not_exited(&lot1(&src, &ex));
    not_exited(&lot2(&src, &ex, at(KE + 20, 700)));
    // the level touched in second KE + 10 (after lot 1's fill, before lot 2's)
    let rows = with_decision(
        with_second(base_rows(20), KE + 10, &[(300, 99.6), (700, 100.0)]),
        TAU + 100,
        100.0,
    );
    let src = src_of(&rows, None);
    not_exited(&lot1(&src, &ex));
    not_exited(&lot2(&src, &ex, at(KE + 20, 700)));
}

#[test]
fn a_far_part_and_the_main_part_decide_together() {
    // `fp`: the lot is two lots of one entry — both exit at the decision trade
    let rows = with_decision(base_rows(20), TAU + 100, 100.0);
    let src = src_of(&rows, None);
    let mut ex = ex_sk(1);
    ex.fp_pct = 30;
    ex.fz_m = 4000;
    let out = lot1(&src, &ex);
    assert_eq!(
        (out.kind, out.exit_ms),
        (ExitKind::StuckBusy, BASE + TAU + 100)
    );
    assert_eq!(
        out.legs.iter().filter(|l| l.ms == BASE + TAU + 100).count(),
        2
    );
}

#[test]
fn the_memo_key_is_the_arguments_and_the_armed_move_is_a_pure_function_of_it() {
    let rows = with_decision(base_rows(20), TAU + 100, 100.0);
    // verify every hit by recomputation
    let src = src_of(&rows, Some(MoveMemo::new(1, 1_000)));
    let ex = ex_sk(1);
    let a = lot1(&src, &ex);
    let b = lot1(&src, &ex);
    assert_eq!(a, b);
    decided(&a, TAU + 100);
    let (moves, hits, distinct, checked) = src.memo.as_ref().expect("memo").counts();
    assert_eq!((moves, hits, distinct, checked), (2, 1, 1, 1));
    // another flag is another key
    let c = lot1(&src, &ex_sk(0));
    assert_eq!(c.kind, ExitKind::StuckBusy);
    assert_eq!(src.memo.as_ref().expect("memo").counts().2, 2);
}

#[test]
fn off_is_the_old_trade_byte_for_byte() {
    // a busy stuck tape, the rule key at its default: the memoised path equals the plain `sim_fill` without any arming
    let rows = with_decision(base_rows(20), TAU + 100, 100.0);
    let src = src_of(&rows, None);
    let ex = ex_test();
    assert_eq!((ex.sk, ex.skf), (0, 1));
    let mem = lot1(&src, &ex);
    let mut cur = crate::breakout::tick::Cursor::new(&src, "T", DAY, 0);
    let plain = crate::breakout::tick::sim_fill(
        &mut || cur.next_tick(),
        entry_ms(),
        -px(100.0),
        Side::Short,
        NATR,
        &ex,
        crate::breakout::tick::FillOpts {
            lc: Some(lc_short()),
            notional: NOTIONAL_U,
            entry_slip_bps: Some(0),
            stop_px: None,
        },
    );
    assert_eq!(mem, plain);
    not_exited(&mem);
    // the key values of an off lot: the level context carries the default state, the guard is not built
    assert_eq!(lc_short().sk, SkCtx::default());
    assert!(!ex.guard_opts());
}

#[test]
fn keys_parse_validate_and_stay_out_of_the_fingerprint_when_off() {
    let p = |l: &str| parse_variant(&format!("x ew=5 {l}")).map(|(_, p)| p);
    let base = p("").unwrap();
    assert_eq!((base.exit.sk, base.exit.skf, base.port.sre), (0, 1, 0));
    let fp = |p: &Params| fingerprint(p);
    assert_eq!(fp(&base), fp(&p("sk=0 skf=1 sre=0").unwrap()));
    let d = fp(&base);
    assert!(
        !d.contains("sk:") && !d.contains("skf") && !d.contains("sre"),
        "{d}"
    );
    let on = p("sk=60").unwrap();
    assert_eq!((on.exit.sk, on.exit.skf), (60, 1));
    assert!(exit_text(&on.exit).contains("sk: 60") && !exit_text(&on.exit).contains("skf"));
    assert!(exit_text(&p("sk=60 skf=0").unwrap().exit).contains("skf: 0"));
    assert!(fp(&p("sk=60 sre=2").unwrap()).contains("sre: 2"));
    assert!(!fp(&p("sk=60 sre=2").unwrap()).contains("srm"));
    assert!(fp(&p("sk=60 sre=2 srm=1").unwrap()).contains("srm: 1"));
    // the exit group: the rule builds a guard and needs the level context
    assert!(on.exit.guard_opts() && on.exit.level_opts());
    // strict values
    for bad in [
        "sk=5",
        "sk=700",
        "sk=60.5",
        "sk=-1",
        "skf=0",
        "skf=2",
        "sre=1",
        "sk=60 sre=3",
        "sk=60 sre=1 reentry=1",
        "sk=60 sre=1 zn=1",
        "srm=1",
        "sk=60 srm=1",
        "sk=60 sre=1 srm=2",
        "sk=60 sre=1 pw=100",
    ] {
        assert!(p(bad).is_err(), "{bad}");
    }
    for ok in [
        "sk=10",
        "sk=600",
        "sk=60 skf=0",
        "sk=60 sre=1",
        "sk=60 skf=0 sre=2",
        "sk=60 sre=1 srm=1",
        "sk=60 sre=1 srm=1 pw=100",
    ] {
        assert!(p(ok).is_ok(), "{ok}");
    }
    // the structures whose lots do not follow lot 1
    let breaks: [fn(&mut Params); 5] = [
        |p| p.exit.lq = 1,
        |p| p.exit.xe = 1,
        |p| p.exit.x2 = 1,
        |p| p.exit.gk = 3,
        |p| p.exit.e1b_pm = 500,
    ];
    for f in breaks {
        let mut q = on.clone();
        f(&mut q);
        assert!(q.validate().is_err());
    }
    // the base cells accept the key (`fu = 1` with the re-entry: `fu` needs reentry = 0 and zn = 0 only)
    let cell = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1";
    for extra in [
        "",
        "sk=60",
        "sk=60 sre=1",
        "sk=60 sre=2",
        "sk=60 sre=1 srm=1",
        "sk=60 skf=0",
    ] {
        let line = format!("{cell} {extra}");
        assert!(p(&line).is_ok(), "{line}: {:?}", p(&line).err());
    }
    // the key line round trip
    assert!(
        crate::breakout::graph::keys_line(&p("sk=60 skf=0 sre=1").unwrap())
            .unwrap()
            .contains("sk=60")
    );
}

// ---- the re-entry through `run_tick` (the state alone, `skf = 0`: the tape needs no quantities)

/// One attempt of a long at minute `t`: the signal trade 10 s in, the fill 20 s in at 100.0, a quiet price (99.95, under the entry) every 5 s, the decision trade 85 s in; with `crash` a trade at 90.0
/// 100 s in (the 5 % stop).
fn attempt(ticks: &mut Vec<Tick>, sigs: &mut Vec<TSig>, t: usize, crash: bool) {
    let b = (t % 1440) as u32 * 60_000;
    sigs.push(TSig {
        ms: (t as i64 / 1440) * DAY_MS + i64::from(b) + 10_000,
        sym: 0,
        level: 0,
        dist: 0,
        t: t as u32,
        day: (t / 1440) as u16,
        idx: ticks.len() as u32 + 1,
        lp: px(101.0),
        far: px(100.5),
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    });
    ticks.push(Tick::new(px(99.9), b, false));
    ticks.push(Tick::new(px(100.0), b + 10_000, false));
    ticks.push(Tick::new(px(100.0), b + 20_000, false)); // the fill
    for k in 1..=13 {
        ticks.push(Tick::new(px(99.95), b + 20_000 + 5_000 * k, true));
    }
    if crash {
        ticks.push(Tick::new(px(90.0), b + 100_000, true));
    }
}

/// `srm = 1`: the released level and the engine's own later signals (the signals carry no zone width).
fn reentry_world(mins: &[(usize, bool)], sre: u8) -> (TickResult, usize) {
    reentry_world_m(mins, sre, u8::from(sre > 0), 0, &[])
}

/// `extra` — trades (ms after the start of the first attempt's minute, price, `bm`) appended after the attempts' own tape; `zone` — the signals' zone width (share of the level ×1e8).
fn reentry_world_m(
    mins: &[(usize, bool)],
    sre: u8,
    srm: u8,
    zone: i64,
    extra: &[(u32, f64, bool)],
) -> (TickResult, usize) {
    let mut p = lv_params();
    let t1 = BORN + 100;
    p.exit.sk = 60;
    p.exit.skf = 0;
    p.port.sre = sre;
    p.port.srm = srm;
    let mut c = level_world();
    let mut ticks = Vec::new();
    let mut sigs = Vec::new();
    // the minutes of the first attempt and the next ones carry the same quiet columns (a re-entry signal made after the first exit is in a later minute)
    for m in t1..t1 + 4 {
        set(&mut c, m, 99.5, 99.6, 99.4, 99.5);
    }
    for (i, &(dt, crash)) in mins.iter().enumerate() {
        let t = t1 + dt;
        for m in t - 5..t {
            set(&mut c, m, 99.5, 99.6, 99.4, 99.5);
        }
        attempt(&mut ticks, &mut sigs, t, crash);
        if i == 0 {
            // the extra trades follow the first attempt's tape (the later attempts are minutes after them)
            let b0 = (t % 1440) as u32 * 60_000;
            for &(off, price, bm) in extra {
                ticks.push(Tick::new(px(price), b0 + off, bm));
            }
        }
    }
    for sg in &mut sigs {
        sg.zone = zone;
    }
    p.validate().expect("the line is valid");
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t1 / 1440), Arc::new(ticks));
    let src = MemSrc(m);
    let syms = [Sym::from_cols("TEST", c, Vec::new())];
    let r = run_tick(
        &syms,
        &sigs,
        Side::Long,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    let n = r.trades.len();
    (r, n)
}

fn kinds(r: &TickResult) -> Vec<(ExitKind, u8)> {
    r.trades.iter().map(|t| (t.kind, t.att)).collect()
}

#[test]
fn without_sre_the_stuck_exit_consumes_the_level() {
    let (r, n) = reentry_world(&[(0, false), (10, false)], 0);
    assert_eq!(n, 1);
    assert_eq!(kinds(&r), vec![(ExitKind::StuckBusy, 1)]);
    assert_eq!(r.rej[0], 1, "the later signal: level consumed");
    // the exit is at the first trade at or after tau = fill second + 61 s
    let tr = &r.trades[0];
    assert_eq!(
        tr.exit_ms % DAY_MS,
        ((BORN + 100) as i64 % 1440) * MIN_MS + 85_000
    );
}

#[test]
fn sre_1_one_re_entry_that_rides_without_the_rule() {
    // signals at +0, +3 (inside the cooldown), +10 (the re-entry), +20 (the level is spent)
    let (r, _) = reentry_world(&[(0, false), (3, false), (10, true), (20, false)], 1);
    assert_eq!(
        kinds(&r),
        vec![(ExitKind::StuckBusy, 1), (ExitKind::HardStop, 2)]
    );
    assert_eq!(r.rej[2], 1, "the signal 3 min after the exit: the cooldown");
    assert_eq!(r.rej[0], 1, "after the second attempt the level is spent");
}

#[test]
fn sre_2_the_second_trade_has_the_rule_once_more_and_there_is_no_third() {
    let (r, _) = reentry_world(&[(0, false), (10, true), (20, false)], 2);
    assert_eq!(
        kinds(&r),
        vec![(ExitKind::StuckBusy, 1), (ExitKind::StuckBusy, 2)]
    );
    assert_eq!(r.rej[0], 1, "no third entry");
}

#[test]
fn the_released_level_lives_sixty_minutes() {
    // +50 min: inside the window — the re-entry; +100 min: later than the deadline — rejected as consumed
    let (r, _) = reentry_world(&[(0, false), (50, false)], 1);
    assert_eq!(r.trades.len(), 2);
    let (r, _) = reentry_world(&[(0, false), (100, false)], 1);
    assert_eq!((r.trades.len(), r.rej[0]), (1, 1));
}

// ---- lot 2 through `run_tick`

#[test]
fn lot_2_follows_lot_1_and_a_lot_2_that_would_fill_after_lot_1_left_never_exists() {
    let mut w = e2_world();
    w.ex.sk = 60;
    w.ex.skf = 0;
    // lot 1 at 99.7 at 10.004 s (fill second 10 s → tau = 71 s); a 99.92 spike in second 20 brings lot 2 in (the second closes at 99.69); the quiet 99.69 afterwards (under the entry)
    let mut t = vec![
        (0, 99.6, false),
        (10_000, 99.7, false),
        (20_000, 99.92, false),
        (20_500, 99.69, true),
    ];
    t.extend((5..=14).map(|k| (k * 5_000, 99.69, true)));
    t.push((71_000, 99.69, true)); // the decision trade
    t.push((75_000, 99.95, false)); // a later approach that would have filled lot 2
    let r = w.run(&t);
    let tr = &r.trades[0];
    let l2 = tr.lot2.as_ref().expect("lot 2 filled at the spike");
    assert_eq!(l2.entry_ms, w.abs(20_004));
    assert_eq!((tr.exit_ms, tr.kind), (w.abs(71_000), ExitKind::StuckBusy));
    assert_eq!((l2.exit_ms, l2.kind), (w.abs(71_000), ExitKind::StuckBusy));
    // no spike before tau: lot 2 would fill at 75 s, after lot 1 left — it does not exist
    let mut t = vec![(0, 99.6, false), (10_000, 99.7, false)];
    t.extend((3..=14).map(|k| (k * 5_000, 99.69, true)));
    t.push((71_000, 99.69, true));
    t.push((75_000, 99.95, false));
    t.push((80_000, 99.9, false)); // the tape goes on: without the rule lot 1 is still open at 75 s
    let r = w.run(&t);
    let tr = &r.trades[0];
    assert!(tr.lot2.is_none(), "lot 2 is cancelled with lot 1 gone");
    assert_eq!((tr.exit_ms, tr.kind), (w.abs(71_000), ExitKind::StuckBusy));
    // the same tape without the rule: lot 2 fills at 75 s
    w.ex.sk = 0;
    w.ex.skf = 1;
    let r = w.run(&t);
    assert!(r.trades[0].lot2.is_some());
}

// ---- the re-entry at the entry line (`srm = 0`)

/// A zone signal of a long (level 101.0, zone 1 % → the zone line `E` = 99.99 in the frame) for the unit tests of `reentry_sig`.
fn zone_sig(lp: f64, zone_pct: f64) -> TSig {
    TSig {
        ms: 0,
        sym: 0,
        level: 0,
        dist: 0,
        t: 0,
        day: DAY as u16,
        idx: 0,
        lp: px(lp),
        far: px(lp),
        ws: false,
        nxt: 0,
        lx: 0,
        zone: (zone_pct / 100.0 * 1e8) as i64,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
        deep: 0,
    }
}

fn line_src(rows: &[(i64, f64)]) -> (MemSrc, Sym) {
    let ticks: Vec<Tick> = rows
        .iter()
        .map(|&(ms, p)| Tick::new(px(p), ms as u32, false))
        .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), DAY), Arc::new(ticks));
    (MemSrc(m), Sym::from_cols("TEST", level_world(), Vec::new()))
}

const EXIT: i64 = BASE + 100_000;

fn sig_at(rows: &[(i64, f64)], sg: &TSig, side: Side) -> Option<TSig> {
    let (src, sym) = line_src(rows);
    crate::breakout::tick::stuck_reentry(&src, &sym, side, sg, EXIT)
}

#[test]
fn the_entry_line_re_entry_needs_a_fresh_approach_from_outside_the_zone() {
    let sg = zone_sig(101.0, 1.0);
    // the exit at 100.0 inside the zone and the price stays inside (or goes toward the level): no approach, nothing to sell
    let inside = [
        (50_000, 100.0),
        (100_000, 100.0),
        (110_000, 100.2),
        (120_000, 100.5),
    ];
    assert!(sig_at(&inside, &sg, Side::Long).is_none());
    // it leaves (99.5 < 99.99), stays out (99.9), comes back (100.1): the trigger is that trade
    let back = [
        (50_000, 100.0),
        (100_000, 100.0),
        (110_000, 99.5),
        (130_000, 99.9),
        (140_000, 100.1),
        (150_000, 100.3),
    ];
    let r = sig_at(&back, &sg, Side::Long).expect("a fresh approach");
    assert_eq!((r.ms, r.day, r.idx), (BASE + 140_000, DAY as u16, 4));
    assert_eq!(r.t as i64, (BASE + 140_000) / MIN_MS);
    assert_eq!((r.lp, r.zone, r.level), (sg.lp, sg.zone, sg.level));
    assert!(r.ws && r.dist > 0 && i64::from(r.dist) < sg.zone);
    // the exit itself outside the zone (the last trade at or before it): the next trade inside is the trigger
    let out_at_exit = [(50_000, 99.5), (100_000, 99.5), (101_000, 100.0)];
    let r = sig_at(&out_at_exit, &sg, Side::Long).expect("approach from the exit price");
    assert_eq!(r.ms, BASE + 101_000);
    // a trade exactly on the zone line is inside
    let on_line = [(100_000, 99.5), (101_000, 99.99)];
    assert_eq!(
        sig_at(&on_line, &sg, Side::Long).map(|r| r.ms),
        Some(BASE + 101_000)
    );
}

#[test]
fn the_entry_line_re_entry_dies_at_the_level_and_after_sixty_minutes() {
    let sg = zone_sig(101.0, 1.0);
    // the level is reached before the approach: nothing (also a jump from outside straight to the level)
    let mut rows = vec![(100_000, 99.5), (110_000, 101.0), (120_000, 100.0)];
    assert!(sig_at(&rows, &sg, Side::Long).is_none());
    rows[1] = (110_000, 102.0);
    assert!(sig_at(&rows, &sg, Side::Long).is_none());
    // the window: the trigger exactly 60 min after the exit is inside, 1 ms later is not
    let w = 60 * MIN_MS;
    let ok = [(100_000, 99.5), (100_000 + w, 100.0)];
    assert!(sig_at(&ok, &sg, Side::Long).is_some());
    let late = [(100_000, 99.5), (100_000 + w + 1, 100.0)];
    assert!(sig_at(&late, &sg, Side::Long).is_none());
    // not a zone signal: a line signal, no zone width, a re-breakout tag
    let back = [(100_000, 99.5), (110_000, 100.0)];
    for f in [
        (|s: &mut TSig| s.lx = px(100.9)) as fn(&mut TSig),
        |s| s.zone = 0,
        |s| s.sw.case = 1,
    ] {
        let mut z = sg;
        f(&mut z);
        assert!(sig_at(&back, &z, Side::Long).is_none());
    }
}

#[test]
fn the_entry_line_of_a_short_is_above_the_level() {
    // short: level 99.7, zone 0.25 % → the zone is [99.7, 99.94925] in real prices; outside = above 99.94925
    let sg = TSig {
        lp: -px(99.7),
        far: -px(99.7),
        ..zone_sig(0.0, 0.25)
    };
    let rows = [
        (100_000, 99.9),
        (110_000, 100.2),
        (120_000, 100.1),
        (130_000, 99.9),
    ];
    let r = sig_at(&rows, &sg, Side::Short).expect("price came back down into the zone");
    assert_eq!(r.ms, BASE + 130_000);
    // the level reached (a real price at or under 99.7) first: nothing
    let rows = [(100_000, 100.2), (110_000, 99.6), (120_000, 99.9)];
    assert!(sig_at(&rows, &sg, Side::Short).is_none());
}

#[test]
fn srm_0_re_enters_at_the_entry_line_inside_the_cooldown_and_the_level_stays_spent() {
    // the zone line E = 101 − 1.5 % = 99.485; the first attempt (zone prices 99.9 … 100.0) exits by the rule at 85 s;
    // 99.3 at 90 s is outside, 99.8 at 95 s comes back in (the signal trade; the entry at the next buyer trade, 96 s) — the re-entry 10 s after the exit, inside the 5-min cooldown;
    // a later natural signal 3 min on finds the level spent
    let zone = 1_500_000;
    let extra = [
        (90_000, 99.3, true),
        (95_000, 99.8, false),
        (96_000, 99.8, false),
        (120_000, 90.0, true),
    ];
    let (r, _) = reentry_world_m(&[(0, false), (3, false)], 1, 0, zone, &extra);
    assert_eq!(
        kinds(&r),
        vec![(ExitKind::StuckBusy, 1), (ExitKind::HardStop, 2)]
    );
    assert_eq!(r.sre, [1, 0, 0, 0, 1], "one signal made, entered");
    let (first, second) = (&r.trades[0], &r.trades[1]);
    assert!(second.entry_ms > first.exit_ms && second.entry_ms - first.exit_ms < 20_000);
    assert_eq!(r.rej[2], 0, "no cooldown rejection of the re-entry");
    assert_eq!(
        r.rej[0], 1,
        "the natural signal 3 min on: the level is spent"
    );
}

#[test]
fn srm_0_without_a_fresh_approach_there_is_no_second_trade_and_srm_1_keeps_the_old_way() {
    let zone = 1_500_000;
    // the price never leaves the zone after the exit: no re-entry signal
    let stay = [(90_000, 99.8, false), (95_000, 99.9, false)];
    let (r, _) = reentry_world_m(&[(0, false)], 1, 0, zone, &stay);
    assert_eq!((r.trades.len(), r.sre), (1, [0, 1, 0, 0, 0]));
    // srm = 1: nothing is made at the entry line; the second trade waits for a later natural signal (after the cooldown)
    let approach = [
        (90_000, 99.3, true),
        (95_000, 99.8, false),
        (96_000, 99.8, false),
    ];
    let (r, _) = reentry_world_m(
        &[(0, false), (3, false), (10, false)],
        1,
        1,
        zone,
        &approach,
    );
    assert_eq!(r.sre, [0; 5]);
    assert_eq!(r.rej[2], 1, "3 min on: the cooldown");
    assert_eq!(r.trades.len(), 2, "10 min on: the re-entry of the old way");
}

#[test]
fn srm_0_sre_2_gives_the_re_entry_the_rule_once_more_and_there_is_no_third() {
    let zone = 1_500_000;
    // the re-entry at 99.8 at 95 s; quiet 99.75 (under the entry) every 5 s until its decision (fill second + 61 s = 156 s)
    let mut extra = vec![
        (90_000, 99.3, true),
        (95_000, 99.8, false),
        (96_000, 99.8, false),
    ];
    extra.extend((20..=33).map(|k| (5_000 * k, 99.75, true)));
    let (r, _) = reentry_world_m(&[(0, false), (5, false)], 2, 0, zone, &extra);
    assert_eq!(
        kinds(&r),
        vec![(ExitKind::StuckBusy, 1), (ExitKind::StuckBusy, 2)]
    );
    assert_eq!(r.sre[0], 1, "only the first attempt makes a signal");
    assert_eq!(r.rej[0], 1, "no third entry");
}
